//! Recovery protocol (`ADR 0008` D-R05.6, `ADR 0011`): deterministic
//! All-Notes-Off sweep driven by the SPSC ring's pending-loss counter, with
//! CAS clearing that cannot erase a concurrent drop, `NoteOn(vel=0)`
//! normalization, and active GM program restoration across recovery passes.

use rp_core::{Channel, ControlValue, MidiEvent, MidiMessage, Note, Program};
use rp_midi::spsc::SpscConsumer;

use crate::engine::SynthEngine;

/// Per-channel active General MIDI program cache kept on the audio thread so
/// hard `recover_all` (`engine.reset()`) restores selected instruments without
/// leaking allocations (`ADR 0011`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProgramTable {
    programs: [Program; 16],
}

impl Default for ProgramTable {
    fn default() -> Self {
        Self::new()
    }
}

impl ProgramTable {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            programs: [Program::ACOUSTIC_GRAND_PIANO; 16],
        }
    }

    pub fn set(&mut self, channel: Channel, program: Program) {
        self.programs[channel.as_usize()] = program;
    }

    #[must_use]
    pub const fn get(&self, channel: Channel) -> Program {
        self.programs[channel.as_usize()]
    }

    /// Re-applies all non-default programs to `engine` after a hard `reset()`.
    pub fn restore<E: SynthEngine + ?Sized>(&self, engine: &mut E) {
        for raw_ch in 0..16_u8 {
            if let Ok(channel) = Channel::new(raw_ch) {
                let program = self.programs[channel.as_usize()];
                if program != Program::ACOUSTIC_GRAND_PIANO {
                    engine.program_change(channel, program);
                }
            }
        }
    }
}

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

fn recover_once<E: SynthEngine + ?Sized>(consumer: &SpscConsumer, engine: &mut E) -> RecoveryStats {
    let mut stats = RecoveryStats::default();
    stats.discarded += consumer.drain(&mut |_| {}) as u64;
    sweep(engine, &mut stats);
    stats
}

/// Pedals off (sustain + sostenuto), explicit note_off for all 128 notes on
/// all 16 channels, then `reset` — deterministic silence (D-R05.6).
fn sweep<E: SynthEngine + ?Sized>(engine: &mut E, stats: &mut RecoveryStats) {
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

/// Runs the recovery protocol until the pending-loss counter is cleared (`D-R05.6`).
pub fn recover_all<E: SynthEngine + ?Sized>(
    consumer: &SpscConsumer,
    engine: &mut E,
) -> RecoveryStats {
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

/// Consumption outcome for the audio-thread pump (`R06` wires this to `AudioOutput`).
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

fn apply_event<E: SynthEngine + ?Sized>(
    engine: &mut E,
    programs: Option<&mut ProgramTable>,
    event: MidiEvent,
) {
    // Normalize NoteOn(velocity == 0) into NoteOff per MIDI 1.0 (ADR 0011).
    match event.message.normalize() {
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
        MidiMessage::ProgramChange { channel, program } => {
            if let Some(table) = programs {
                table.set(channel, program);
            }
            engine.program_change(channel, program);
        }
        MidiMessage::PitchBend { channel, value } => engine.pitch_bend(channel, value),
    }
}

/// One audio-callback pump preserving active GM programs across `recover_all`,
/// invoking `observer` for each valid `MidiEvent` applied on the RT thread.
pub fn pump_with_programs_and_observer<E: SynthEngine + ?Sized>(
    consumer: &SpscConsumer,
    engine: &mut E,
    programs: &mut ProgramTable,
    max: usize,
    observer: &mut impl FnMut(MidiEvent),
) -> PumpOutcome {
    let mut applied = 0;
    let mut saw_loss = false;
    applied += consumer.drain_limited(max, &mut |event| {
        observer(event);
        apply_event(engine, Some(programs), event);
    });
    saw_loss |= consumer.lost() > 0;

    if saw_loss {
        let mut stats = recover_all(consumer, engine);
        if !consumer.closed() {
            programs.restore(engine);
            let post = consumer.drain_limited(max, &mut |event| {
                observer(event);
                apply_event(engine, Some(programs), event);
            });
            return PumpOutcome::Recovered(stats, post);
        }
        let post = consumer.drain_limited(max, &mut |event| {
            observer(event);
            apply_event(engine, Some(programs), event);
        });
        let fin = finalize(engine);
        stats.notes_off += fin.notes_off;
        stats.pedals_cleared += fin.pedals_cleared;
        stats.cleared = true;
        return PumpOutcome::Ended(stats, post);
    }

    if consumer.closed() {
        consumer.drain(&mut |event| {
            observer(event);
            apply_event(engine, Some(programs), event);
        });
        let stats = finalize(engine);
        return PumpOutcome::Ended(stats, 0);
    }

    PumpOutcome::Applied(applied)
}

/// One audio-callback pump preserving active GM programs across `recover_all`.
pub fn pump_with_programs<E: SynthEngine + ?Sized>(
    consumer: &SpscConsumer,
    engine: &mut E,
    programs: &mut ProgramTable,
    max: usize,
) -> PumpOutcome {
    pump_with_programs_and_observer(consumer, engine, programs, max, &mut |_| {})
}

/// Stateless convenience pump (preserves ADR 0008 signature for headless callers).
pub fn pump<E: SynthEngine + ?Sized>(
    consumer: &SpscConsumer,
    engine: &mut E,
    max: usize,
) -> PumpOutcome {
    let mut scratch_programs = ProgramTable::new();
    pump_with_programs(consumer, engine, &mut scratch_programs, max)
}

fn finalize<E: SynthEngine + ?Sized>(engine: &mut E) -> RecoveryStats {
    let mut stats = RecoveryStats::default();
    sweep(engine, &mut stats);
    stats.cleared = true;
    stats
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::null::NullSynth;
    use rp_core::{MidiEvent, MidiMessage, TimestampUs, Velocity};
    use rp_midi::spsc;

    fn event(seq: u64) -> MidiEvent {
        MidiEvent {
            timestamp_us: TimestampUs::from_micros(seq),
            message: MidiMessage::NoteOn {
                channel: Channel::new(0).expect("valid"),
                note: Note::new(60).expect("valid"),
                velocity: Velocity::new(100).expect("valid"),
            },
        }
    }

    #[test]
    fn recovery_clears_loss_and_sweeps_every_note() {
        let (producer, consumer) = spsc::new(4).expect("valid capacity");
        let mut engine = NullSynth::new(48_000);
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
        for seq in 10..20 {
            producer.push(event(seq)).ok();
        }
        assert!(consumer.lost() > 0, "saturation must signal loss");
        match pump(&consumer, &mut engine, 16) {
            PumpOutcome::Recovered(stats, post) => {
                assert!(stats.cleared);
                assert_eq!(post, 0);
            }
            other => panic!("expected Recovered, got {other:?}"),
        }
        assert_eq!(consumer.lost(), 0, "recovery closed the ledger");
        for seq in 30..33 {
            producer.push(event(seq)).expect("room after recovery");
        }
        match pump(&consumer, &mut engine, 16) {
            PumpOutcome::Applied(n) => assert_eq!(n, 3),
            other => panic!("expected Applied after recovery, got {other:?}"),
        }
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
        drop(producer);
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

    #[test]
    fn normalizes_zero_velocity_note_on_and_restores_programs_after_recovery() {
        let (producer, consumer) = spsc::new(4).expect("valid capacity");
        let mut engine = NullSynth::new(48_000);
        let mut programs = ProgramTable::new();
        let ch0 = Channel::new(0).expect("valid");
        let violin = Program::new(40).expect("valid");

        producer
            .push(MidiEvent::new(
                TimestampUs::from_micros(1),
                MidiMessage::ProgramChange {
                    channel: ch0,
                    program: violin,
                },
            ))
            .expect("room");
        producer
            .push(MidiEvent::new(
                TimestampUs::from_micros(2),
                MidiMessage::NoteOn {
                    channel: ch0,
                    note: Note::new(60).expect("valid"),
                    velocity: Velocity::new(0).expect("valid"),
                },
            ))
            .expect("room");

        assert!(matches!(
            pump_with_programs(&consumer, &mut engine, &mut programs, 8),
            PumpOutcome::Applied(2)
        ));
        let (note_ons, note_offs, ..) = engine.counters();
        assert_eq!(note_ons, 0, "NoteOn(vel=0) must normalize to NoteOff");
        assert_eq!(note_offs, 1);
        assert_eq!(engine.channel_program(ch0), violin);

        // Overflow the ring to force recovery (reset + program restoration).
        for seq in 10..20 {
            producer.push(event(seq)).ok();
        }
        assert!(matches!(
            pump_with_programs(&consumer, &mut engine, &mut programs, 8),
            PumpOutcome::Recovered(stats, _) if stats.cleared
        ));
        assert_eq!(
            engine.channel_program(ch0),
            violin,
            "active GM program must be restored after hard reset recovery"
        );
    }
}
