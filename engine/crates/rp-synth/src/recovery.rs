//! Recovery protocol (ADR 0008, `D-R05.6`): deterministic All-Notes-Off sweep
//! driven by the SPSC ring's pending-loss counter, with the CAS clearing rule
//! that cannot erase a concurrent drop.

use rp_core::{Channel, ControlValue, Note};
use rp_midi::spsc::SpscConsumer;

use crate::engine::SynthEngine;

/// What one recovery pass did (distinct accounting, ADR 0008).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RecoveryStats {
    /// Stale pending events discarded by the drain-and-discard step.
    pub discarded: u64,
    /// Pedals cleared (sustain + sostenuto per channel).
    pub pedals_cleared: u32,
    /// Explicit `note_off` calls issued.
    pub notes_off: u32,
    /// How many recovery passes ran (grows while losses keep arriving).
    pub passes: u32,
    /// Whether the pending-loss counter was successfully cleared (recovery closed).
    pub cleared: bool,
}

/// Drains and discards every pending event (stale after a loss), then clears
/// pedals and silences every note on every channel, then resets the engine.
fn recover_once<E: SynthEngine>(consumer: &SpscConsumer, engine: &mut E) -> RecoveryStats {
    let mut stats = RecoveryStats::default();
    // 1. Drain-and-discard: stale queued events would re-trigger notes after
    //    the sweep; during recovery only the clean state is accepted.
    stats.discarded += consumer.drain(&mut |_| {}) as u64;
    // 2. Pedals first: CC123 does not silence voices held by sustain/sostenuto.
    // 3. Explicit note_off for every note on every channel.
    // 4. Reset: drops any remaining voice regardless of pedal state.
    sweep(engine, &mut stats);
    stats
}

/// Pedals off (sustain + sostenuto), explicit note_off for all 128 notes on
/// all 16 channels, then `reset` — deterministic silence (D-R05.6).
fn sweep<E: SynthEngine>(engine: &mut E, stats: &mut RecoveryStats) {
    for raw_channel in 0..16_u8 {
        if let (Ok(channel), Ok(zero)) = (Channel::new(raw_channel), ControlValue::new(0)) {
            engine.control_change(channel, 64, zero);
            engine.control_change(channel, 66, zero);
            stats.pedals_cleared += 2;
        }
    }
    for raw_channel in 0..16_u8 {
        if let Ok(channel) = Channel::new(raw_channel) {
            for raw_note in 0..=127_u8 {
                if let Ok(note) = Note::new(raw_note) {
                    engine.note_off(channel, note);
                    stats.notes_off += 1;
                }
            }
        }
    }
    engine.reset();
}

/// Runs the recovery protocol until the pending-loss counter is successfully
/// cleared (ADR 0008, `D-R05.6`):
///
/// ```text
/// loop {
///     v = lost.load(Acquire);
///     if v == 0 { break; }              // nothing pending
///     recover_once();
///     if lost.compare_exchange(v, 0) { break; }  // CAS fails ⇒ new drop ⇒ new pass
/// }
/// ```
///
/// A drop occurring during a pass makes the CAS fail (the counter moved), so
/// no loss signal can be erased. Events arriving during recovery stay in the
/// ring and are processed normally on the first pass after the CAS succeeds.
pub fn recover_all<E: SynthEngine>(consumer: &SpscConsumer, engine: &mut E) -> RecoveryStats {
    let mut stats = RecoveryStats::default();
    loop {
        let pending = consumer.lost();
        if pending == 0 {
            stats.cleared = true;
            break;
        }
        let pass = recover_once(consumer, engine);
        stats.discarded += pass.discarded;
        stats.pedals_cleared += pass.pedals_cleared;
        stats.notes_off += pass.notes_off;
        stats.passes += 1;
        if consumer.clear_lost_if(pending) {
            stats.cleared = true;
            break;
        }
    }
    stats
}

/// Consumption outcome for the audio-thread pump (`R06` wires this to `cpal`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PumpOutcome {
    /// Events were drained and applied normally.
    Applied(usize),
    /// A loss was signalled and the deterministic recovery ran; the second
    /// value counts valid events applied after the sweep.
    Recovered(RecoveryStats, usize),
    /// The producer side is gone; the sweep ran — the session ends in silence.
    /// The second value counts valid events applied after the sweep.
    Ended(RecoveryStats, usize),
}

fn apply_event<E: SynthEngine>(engine: &mut E, event: rp_core::MidiEvent) {
    use rp_core::MidiMessage;
    match event.message {
        MidiMessage::NoteOn {
            channel,
            note,
            velocity,
        } => engine.note_on(channel, note, velocity),
        MidiMessage::NoteOff { channel, note, .. } => engine.note_off(channel, note),
        MidiMessage::ControlChange {
            channel,
            controller,
            value,
        } => engine.control_change(channel, controller, value),
    }
}

/// One audio-callback pump: drains up to `max` events into the engine, running
/// the deterministic recovery when a loss is signalled. Returns
/// [`PumpOutcome::Ended`] once the producer is gone and the sweep ran.
///
/// Drain limit per callback is explicit (`max`) — ADR 0008 D-R05.7.
pub fn pump<E: SynthEngine>(consumer: &SpscConsumer, engine: &mut E, max: usize) -> PumpOutcome {
    let mut applied = 0;
    let mut saw_loss = false;
    applied += consumer.drain_limited(max, &mut |event| {
        apply_event(engine, event);
    });
    saw_loss |= consumer.lost() > 0;

    if saw_loss {
        let mut stats = recover_all(consumer, engine);
        if !consumer.closed() {
            // Events that arrived during the sweep are valid; process them
            // normally within the same callback's drain limit.
            let post = consumer.drain_limited(max, &mut |event| {
                apply_event(engine, event);
            });
            return PumpOutcome::Recovered(stats, post);
        }
        // Producer gone: pending stale events were discarded by the recovery;
        // process whatever valid arrived afterwards, then the final sweep.
        let post = consumer.drain_limited(max, &mut |event| {
            apply_event(engine, event);
        });
        let fin = finalize(engine);
        stats.notes_off += fin.notes_off;
        stats.pedals_cleared += fin.pedals_cleared;
        stats.cleared = true;
        return PumpOutcome::Ended(stats, post);
    }

    if consumer.closed() {
        // Producer gone without loss: process the remaining pending events
        // (they are real), then the deterministic shutdown sweep.
        consumer.drain(&mut |event| {
            apply_event(engine, event);
        });
        let stats = finalize(engine);
        return PumpOutcome::Ended(stats, 0);
    }

    PumpOutcome::Applied(applied)
}

/// Deterministic shutdown sweep: pedals off, all notes off, engine reset.
fn finalize<E: SynthEngine>(engine: &mut E) -> RecoveryStats {
    let mut stats = RecoveryStats::default();
    sweep(engine, &mut stats);
    stats.cleared = true;
    stats
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::null::NullSynth;
    use rp_core::{MidiEvent, MidiMessage, TimestampUs};
    use rp_midi::spsc;

    fn event(seq: u64) -> MidiEvent {
        MidiEvent {
            timestamp_us: TimestampUs::from_micros(seq),
            message: MidiMessage::NoteOn {
                channel: Channel::new(0).expect("valid"),
                note: Note::new(60).expect("valid"),
                velocity: rp_core::Velocity::new(100).expect("valid"),
            },
        }
    }

    #[test]
    fn recovery_clears_loss_and_sweeps_every_note() {
        let (producer, consumer) = spsc::new(4).expect("valid capacity");
        let mut engine = NullSynth::new(48_000);
        // Saturate: 4 queued, 6 dropped ⇒ lost = 6 pending.
        for seq in 0..10 {
            producer.push(event(seq)).ok();
        }
        assert!(consumer.lost() > 0);
        let stats = recover_all(&consumer, &mut engine);
        assert_eq!(stats.discarded, 4);
        assert_eq!(stats.passes, 1);
        assert!(stats.cleared);
        assert_eq!(consumer.lost(), 0, "recovery closed the ledger");
        let (_, _, control_changes, _, resets) = engine.counters();
        assert_eq!(control_changes, 32, "16 channels × sustain + sostenuto");
        assert_eq!(resets, 1);
        // Ring ledger stays consistent after the drain-and-discard.
        let ring = consumer.stats();
        assert_eq!(ring.pushed - ring.popped, ring.queued());
    }

    #[test]
    fn pump_applies_recovers_and_resumes_after_loss() {
        let (producer, consumer) = spsc::new(8).expect("valid capacity");
        let mut engine = NullSynth::new(48_000);
        for seq in 0..5 {
            producer.push(event(seq)).expect("room");
        }
        match pump(&consumer, &mut engine, 16) {
            PumpOutcome::Applied(n) => assert_eq!(n, 5),
            other => panic!("expected Applied, got {other:?}"),
        }
        // Saturate: 8 fill the ring, the remaining 7 are dropped (lost).
        for seq in 10..20 {
            producer.push(event(seq)).ok();
        }
        assert!(consumer.lost() > 0, "saturation must signal loss");
        match pump(&consumer, &mut engine, 16) {
            PumpOutcome::Recovered(stats, post) => {
                assert!(stats.cleared);
                // Producer stopped before the post-recovery drain: nothing new.
                assert_eq!(post, 0);
            }
            other => panic!("expected Recovered, got {other:?}"),
        }
        assert_eq!(consumer.lost(), 0, "recovery closed the ledger");
        // The ring is healthy after recovery: new events flow normally.
        for seq in 30..33 {
            producer.push(event(seq)).expect("room after recovery");
        }
        match pump(&consumer, &mut engine, 16) {
            PumpOutcome::Applied(n) => assert_eq!(n, 3),
            other => panic!("expected Applied after recovery, got {other:?}"),
        }
        // Deterministic shutdown sweep on producer shutdown.
        drop(producer);
        match pump(&consumer, &mut engine, 16) {
            PumpOutcome::Ended(stats, _) => assert!(stats.cleared),
            other => panic!("expected Ended, got {other:?}"),
        }
    }

    #[test]
    fn pump_ends_in_silence_after_producer_shutdown() {
        let (producer, consumer) = spsc::new(8).expect("valid capacity");
        let mut engine = NullSynth::new(48_000);
        for seq in 0..3 {
            producer.push(event(seq)).expect("room");
        }
        drop(producer); // producer gone with pending events
        match pump(&consumer, &mut engine, 16) {
            PumpOutcome::Ended(stats, _) => {
                assert!(stats.cleared);
                assert_eq!(stats.notes_off, 128 * 16, "deterministic full sweep");
            }
            other => panic!("expected Ended, got {other:?}"),
        }
        let (_, note_offs, .., resets) = engine.counters();
        assert_eq!(resets, 1);
        assert!(note_offs >= 2048, "All-Notes-Off sweep ran (128×16)");
        assert_eq!(engine.sample_rate(), 48_000);
    }
}
