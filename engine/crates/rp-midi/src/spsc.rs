//! Lock-free SPSC ring carrying `MidiEvent` from the collection thread to the
//! audio thread (ADR 0008, D-R05.3/D-R05.6/D-R05.7).
//!
//! Implementation is 100 % safe (`unsafe_code = "forbid"`): each slot is a pair
//! of `AtomicU64` (a `MidiEvent` fits in 128 bits) plus a per-slot turn counter
//! counting *slot cycles* (`idx / capacity`). The `Release`/`Acquire` pair on
//! the turn counter publishes and acquires the payload with no pointer
//! dereference. Handles are `Send` but deliberately `!Sync` and non-`Clone`,
//! so one producer and one consumer are guaranteed by the type system.
//!
//! Wait-free delimitation (ADR 0008): the producer completes in O(1) steps
//! (single attempt: push or drop, never spins); the consumer drains at most
//! `capacity` events per call — bounded by a constant, independent of the
//! other thread's progress or scheduling.

use std::cell::Cell;
use std::marker::PhantomData;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use rp_core::{MidiEvent, MidiMessage};

/// Default ring capacity (matches `MidirBackend`'s inbound queue).
pub const DEFAULT_CAPACITY: usize = 2048;

const KIND_NOTE_ON: u64 = 0;
const KIND_NOTE_OFF: u64 = 1;
const KIND_CONTROL_CHANGE: u64 = 2;
const KIND_PROGRAM_CHANGE: u64 = 3;
const KIND_PITCH_BEND: u64 = 4;

/// Point-in-time snapshot of the ring counters (distinct accounting per
/// ADR 0008: pushed/received, popped, dropped, lost and closed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RingStats {
    /// Events accepted by the producer.
    pub pushed: u64,
    /// Events consumed by the consumer.
    pub popped: u64,
    /// Events discarded because the ring was full.
    pub dropped: u64,
    /// Drops pending recovery (`D-R05.6`); cleared only via the CAS protocol.
    pub lost: u64,
    /// Whether the producer side is gone.
    pub closed: bool,
}

impl RingStats {
    /// Events currently in flight (`pushed - popped`); drops never entered the ring.
    #[must_use]
    pub fn queued(&self) -> u64 {
        self.pushed.saturating_sub(self.popped)
    }
}

#[derive(Debug)]
struct Shared {
    lo: Box<[AtomicU64]>,
    hi: Box<[AtomicU64]>,
    turn: Box<[AtomicU64]>,
    capacity: u64,
    pushed: AtomicU64,
    popped: AtomicU64,
    dropped: AtomicU64,
    lost: AtomicU64,
    closed: AtomicBool,
}

impl Shared {
    fn encode(event: &MidiEvent) -> (u64, u64) {
        let (kind, channel_bits, d1, d2) = match &event.message {
            MidiMessage::NoteOn {
                channel,
                note,
                velocity,
            } => (
                KIND_NOTE_ON,
                u64::from(channel.as_u8()),
                note.as_u8(),
                velocity.as_u8(),
            ),
            MidiMessage::NoteOff {
                channel,
                note,
                velocity,
            } => (
                KIND_NOTE_OFF,
                u64::from(channel.as_u8()),
                note.as_u8(),
                velocity.as_u8(),
            ),
            MidiMessage::ControlChange {
                channel,
                controller,
                value,
            } => (
                KIND_CONTROL_CHANGE,
                u64::from(channel.as_u8()),
                *controller,
                value.as_u8(),
            ),
            MidiMessage::ProgramChange { channel, program } => (
                KIND_PROGRAM_CHANGE,
                u64::from(channel.as_u8()),
                program.as_u8(),
                0,
            ),
            MidiMessage::PitchBend { channel, value } => {
                let (lsb, msb) = value.to_lsb_msb();
                (KIND_PITCH_BEND, u64::from(channel.as_u8()), lsb, msb)
            }
        };
        // Payload layout: lo = timestamp (µs); hi = kind[3] | channel[4] | d1[8] | d2[8].
        (
            event.timestamp_us.as_micros(),
            (kind << 20) | (channel_bits << 16) | (u64::from(d1) << 8) | u64::from(d2),
        )
    }

    fn decode(lo: u64, hi: u64) -> Option<MidiEvent> {
        let kind = (hi >> 20) & 0x7;
        // All encoded fields are 7-bit/4-bit by construction, so every
        // validation below succeeds for slots written by `encode`; a `None`
        // here would mean memory corruption, counted as `lost` by the caller.
        let channel = rp_core::Channel::new(((hi >> 16) & 0xF) as u8).ok()?;
        let d1 = ((hi >> 8) & 0xFF) as u8;
        let d2 = (hi & 0xFF) as u8;
        let message = match kind {
            KIND_NOTE_ON => MidiMessage::NoteOn {
                channel,
                note: rp_core::Note::new(d1).ok()?,
                velocity: rp_core::Velocity::new(d2).ok()?,
            },
            KIND_NOTE_OFF => MidiMessage::NoteOff {
                channel,
                note: rp_core::Note::new(d1).ok()?,
                velocity: rp_core::Velocity::new(d2).ok()?,
            },
            KIND_CONTROL_CHANGE => MidiMessage::ControlChange {
                channel,
                controller: d1,
                value: rp_core::ControlValue::new(d2).ok()?,
            },
            KIND_PROGRAM_CHANGE => MidiMessage::ProgramChange {
                channel,
                program: rp_core::Program::new(d1).ok()?,
            },
            KIND_PITCH_BEND => MidiMessage::PitchBend {
                channel,
                value: rp_core::PitchBend::from_lsb_msb(d1, d2).ok()?,
            },
            _ => return None,
        };
        Some(MidiEvent {
            timestamp_us: rp_core::TimestampUs::from_micros(lo),
            message,
        })
    }
}

/// Single producer handle (collection thread). `Send` but `!Sync` and
/// non-`Clone`: exclusivity is enforced by the type system (D-R05.7).
pub struct SpscProducer {
    shared: Arc<Shared>,
    next: Cell<u64>,
    _single_thread: PhantomData<Cell<()>>,
}

/// Single consumer handle (audio thread). Same exclusivity guarantees.
pub struct SpscConsumer {
    shared: Arc<Shared>,
    next: Cell<u64>,
    _single_thread: PhantomData<Cell<()>>,
}

/// Creates the ring. `capacity` must be a power of two and at least 2.
///
/// # Errors
/// Returns an error when `capacity` is not a power of two or is below 2.
pub fn new(capacity: usize) -> Result<(SpscProducer, SpscConsumer), String> {
    if capacity < 2 || !capacity.is_power_of_two() {
        return Err(format!(
            "capacity must be a power of two >= 2, got {capacity}"
        ));
    }
    let shared = Shared {
        lo: (0..capacity).map(|_| AtomicU64::new(0)).collect(),
        hi: (0..capacity).map(|_| AtomicU64::new(0)).collect(),
        // Cycle 0 is free for every slot.
        turn: (0..capacity).map(|_| AtomicU64::new(0)).collect(),
        capacity: capacity as u64,
        pushed: AtomicU64::new(0),
        popped: AtomicU64::new(0),
        dropped: AtomicU64::new(0),
        lost: AtomicU64::new(0),
        closed: AtomicBool::new(false),
    };
    let shared = Arc::new(shared);
    let producer = SpscProducer {
        shared: Arc::clone(&shared),
        next: Cell::new(0),
        _single_thread: PhantomData,
    };
    let consumer = SpscConsumer {
        shared,
        next: Cell::new(0),
        _single_thread: PhantomData,
    };
    Ok((producer, consumer))
}

/// Creates a ring whose logical stream starts at `next` (test-only: used to
/// exercise counter wraparound by seeding turns near `u64::MAX`).
#[cfg(test)]
pub(crate) fn seeded(next: u64, capacity: usize) -> (SpscProducer, SpscConsumer) {
    let (producer, consumer) = new(capacity).expect("test capacity is a valid power of two");
    let shared = &*producer.shared;
    for i in 0..capacity {
        let idx = next.wrapping_add(i as u64);
        let slot = (idx % shared.capacity) as usize;
        let cycle = idx / shared.capacity;
        shared.turn[slot].store(cycle.wrapping_mul(2), Ordering::Relaxed);
    }
    producer.next.set(next);
    consumer.next.set(next);
    (producer, consumer)
}

impl SpscProducer {
    /// Non-blocking push: either the event enters the ring (`Ok(())`) or the
    /// ring is full and the event is counted as dropped/lost (`Err(event)`).
    /// Wait-free O(1); never spins, blocks or allocates.
    pub fn push(&self, event: MidiEvent) -> Result<(), MidiEvent> {
        let shared = &*self.shared;
        let idx = self.next.get();
        let slot = (idx % shared.capacity) as usize;
        let cycle = idx / shared.capacity;
        // turn == 2*cycle => free for this cycle; turn == 2*cycle + 1 => full.
        let d = shared.turn[slot]
            .load(Ordering::Acquire)
            .wrapping_sub(cycle.wrapping_mul(2));
        if d != 0 {
            shared.dropped.fetch_add(1, Ordering::Relaxed);
            shared.lost.fetch_add(1, Ordering::Relaxed);
            return Err(event);
        }
        let (lo, hi) = Shared::encode(&event);
        shared.lo[slot].store(lo, Ordering::Relaxed);
        shared.hi[slot].store(hi, Ordering::Relaxed);
        shared.turn[slot].store(cycle.wrapping_mul(2) + 1, Ordering::Release);
        self.next.set(idx.wrapping_add(1));
        shared.pushed.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    /// Point-in-time counter snapshot.
    #[must_use]
    pub fn stats(&self) -> RingStats {
        self.shared.stats()
    }
}

impl Drop for SpscProducer {
    fn drop(&mut self) {
        self.shared.closed.store(true, Ordering::Release);
    }
}

impl SpscConsumer {
    /// Pops one event if the head slot is full. Wait-free O(1).
    pub fn pop(&self) -> Option<MidiEvent> {
        let shared = &*self.shared;
        let idx = self.next.get();
        let slot = (idx % shared.capacity) as usize;
        let cycle = idx / shared.capacity;
        // turn == 2*cycle + 1 => a produced event awaits; anything else means
        // the slot is not ready for this cycle.
        let d = shared.turn[slot]
            .load(Ordering::Acquire)
            .wrapping_sub(cycle.wrapping_mul(2) + 1);
        if d != 0 {
            return None;
        }
        let lo = shared.lo[slot].load(Ordering::Relaxed);
        let hi = shared.hi[slot].load(Ordering::Relaxed);
        shared.turn[slot].store(cycle.wrapping_mul(2) + 2, Ordering::Release);
        self.next.set(idx.wrapping_add(1));
        match Shared::decode(lo, hi) {
            Some(event) => {
                shared.popped.fetch_add(1, Ordering::Relaxed);
                Some(event)
            }
            // Structurally unreachable (payload is encoded from validated
            // fields); counted as a lost/dropped event to keep the ledger
            // consistent without panicking in the audio path.
            None => {
                shared.lost.fetch_add(1, Ordering::Relaxed);
                shared.dropped.fetch_add(1, Ordering::Relaxed);
                None
            }
        }
    }

    /// Drains at most `max` pending events through `f` (explicit per-callback
    /// limit, ADR 0008 D-R05.7). Returns the number of drained events.
    pub fn drain_limited(&self, max: usize, f: &mut impl FnMut(MidiEvent)) -> usize {
        let mut drained = 0;
        while drained < max {
            match self.pop() {
                Some(event) => {
                    f(event);
                    drained += 1;
                }
                None => break,
            }
        }
        drained
    }

    /// Drains all pending events up to the ring capacity.
    pub fn drain(&self, f: &mut impl FnMut(MidiEvent)) -> usize {
        self.drain_limited(self.shared.capacity as usize, f)
    }

    /// Pending-loss counter (`D-R05.6`).
    #[must_use]
    pub fn lost(&self) -> u64 {
        self.shared.lost.load(Ordering::Acquire)
    }

    /// Clears the pending-loss counter only if it still equals `expected`;
    /// a concurrent drop makes this fail and the recovery restarts.
    pub fn clear_lost_if(&self, expected: u64) -> bool {
        self.shared
            .lost
            .compare_exchange(expected, 0, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }

    /// Whether the producer side is gone (`Drop` on `SpscProducer`).
    #[must_use]
    pub fn closed(&self) -> bool {
        self.shared.closed.load(Ordering::Acquire)
    }

    /// Point-in-time counter snapshot.
    #[must_use]
    pub fn stats(&self) -> RingStats {
        self.shared.stats()
    }
}

impl Shared {
    fn stats(&self) -> RingStats {
        RingStats {
            pushed: self.pushed.load(Ordering::Relaxed),
            popped: self.popped.load(Ordering::Relaxed),
            dropped: self.dropped.load(Ordering::Relaxed),
            lost: self.lost.load(Ordering::Relaxed),
            closed: self.closed.load(Ordering::Acquire),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rp_core::{Channel, MidiMessage, Note, TimestampUs, Velocity};

    fn event(seq: u64) -> MidiEvent {
        MidiEvent {
            timestamp_us: TimestampUs::from_micros(seq),
            message: MidiMessage::NoteOn {
                channel: Channel::new(0).expect("0 is a valid channel"),
                note: Note::new(60).expect("60 is a valid note"),
                velocity: Velocity::new(100).expect("100 is a valid velocity"),
            },
        }
    }

    fn seq_of(event: &MidiEvent) -> u64 {
        event.timestamp_us.as_micros()
    }

    #[test]
    fn fifo_single_thread_and_payload_integrity() {
        let (producer, consumer) = new(8).expect("valid capacity");
        for round in 0..8_u64 {
            for i in 0..8_u64 {
                let seq = round * 8 + i;
                producer.push(event(seq)).expect("ring has room this round");
            }
            for i in 0..8_u64 {
                let seq = round * 8 + i;
                let event = consumer.pop().expect("event was pushed");
                assert_eq!(seq_of(&event), seq, "FIFO order");
                assert!(matches!(event.message, MidiMessage::NoteOn { .. }));
            }
        }
        assert!(consumer.pop().is_none());
        let stats = consumer.stats();
        assert_eq!(stats.pushed, 64);
        assert_eq!(stats.popped, 64);
        assert_eq!(stats.queued(), 0);
        assert_eq!(stats.dropped, 0);
        assert_eq!(stats.lost, 0);
    }

    #[test]
    fn drop_counting_when_full() {
        let (producer, consumer) = new(4).expect("valid capacity");
        for seq in 0..10 {
            producer.push(event(seq)).ok();
        }
        let stats = consumer.stats();
        assert_eq!(stats.pushed, 4);
        assert_eq!(stats.dropped, 6);
        assert_eq!(stats.lost, 6);
        // Distinct ledgers: queued holds what was accepted and not yet popped;
        // drops are accounted separately (ADR 0008).
        assert_eq!(stats.queued(), 4);
        assert_eq!(stats.pushed - stats.popped, stats.queued());
        for seq in 0..4 {
            let event = consumer.pop().expect("first 4 events are in the ring");
            assert_eq!(seq_of(&event), seq, "FIFO preserved for queued events");
        }
    }

    #[test]
    fn slot_reuse_survives_thousands_of_rewrites() {
        let (producer, consumer) = new(4).expect("valid capacity");
        for seq in 0..10_000 {
            producer.push(event(seq)).ok();
            if let Some(event) = consumer.pop() {
                assert_eq!(seq_of(&event), seq, "payload integrity across slot reuse");
            }
        }
        assert_eq!(consumer.stats().dropped, 0);
    }

    #[test]
    fn relative_delta_comparison_adjacent_to_the_u64_boundary() {
        // Seed turns adjacent to the u64 boundary (cycle 2^63-3 => turn
        // values 2^64-6..2^64-2) and run the wrapping_sub comparisons there.
        // Bound analysis: the logical stream (idx) itself wraps only after
        // 2^64 events (centuries at any realistic rate), so the turn counter
        // never wraps in practice; this test exercises the comparison
        // arithmetic in the highest reachable turn region instead.
        let (producer, consumer) = seeded(u64::MAX - 6, 2);
        for seq in (u64::MAX - 6)..=(u64::MAX - 3) {
            producer.push(event(seq)).expect("seeded slot is free");
            let event = consumer.pop().expect("event was just produced");
            assert_eq!(seq_of(&event), seq, "FIFO with turns near u64::MAX");
        }
        // Back to ordinary indices: the ring keeps working.
        producer
            .push(event(0))
            .expect("ordinary push after boundary region");
        let event = consumer.pop().expect("ordinary pop after boundary region");
        assert_eq!(seq_of(&event), 0);
    }

    #[test]
    fn producer_drop_marks_closed() {
        let (producer, consumer) = new(4).expect("valid capacity");
        producer.push(event(1)).expect("ring has room");
        assert!(!consumer.closed());
        drop(producer);
        assert!(consumer.closed(), "closed flag must be visible after Drop");
    }

    #[test]
    fn drain_limited_respects_the_explicit_bound() {
        let (producer, consumer) = new(8).expect("valid capacity");
        for seq in 0..6 {
            producer.push(event(seq)).expect("ring has room");
        }
        let mut seen = Vec::new();
        let drained = consumer.drain_limited(2, &mut |e| seen.push(seq_of(&e)));
        assert_eq!(drained, 2);
        assert_eq!(seen, vec![0, 1]);
        let drained = consumer.drain(&mut |e| seen.push(seq_of(&e)));
        assert_eq!(drained, 4);
        assert_eq!(seen, vec![0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn round_trips_program_change_and_pitch_bend_in_3bit_kind() {
        let (producer, consumer) = new(4).expect("valid capacity");
        let ch = Channel::new(9).expect("valid percussion channel");
        let pc = MidiEvent::new(
            TimestampUs::from_micros(42),
            MidiMessage::ProgramChange {
                channel: ch,
                program: rp_core::Program::new(40).expect("valid"),
            },
        );
        let pb = MidiEvent::new(
            TimestampUs::from_micros(99),
            MidiMessage::PitchBend {
                channel: Channel::new(2).expect("valid"),
                value: rp_core::PitchBend::new(12_345).expect("valid"),
            },
        );
        producer.push(pc).expect("room");
        producer.push(pb).expect("room");
        assert_eq!(consumer.pop(), Some(pc));
        assert_eq!(consumer.pop(), Some(pb));
    }
}
