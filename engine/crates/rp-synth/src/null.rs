//! `NullSynth` — headless no-op engine (`ADR 0008` D-R05.4, `ADR 0011`).
//!
//! Accepts every event and renders silence, keeping per-kind counters so the
//! audio topology, the recovery protocol and the CI (3 SOs) can be exercised
//! without a SoundFont or an audio device.

use rp_core::{Channel, ControlValue, Note, PitchBend, Program, Velocity};

use crate::engine::{ReleaseMode, SynthEngine};

/// No-op engine: deterministic silence with observable counters.
#[derive(Debug)]
pub struct NullSynth {
    sample_rate: u32,
    note_ons: u64,
    note_offs: u64,
    control_changes: u64,
    program_changes: u64,
    pitch_bends: u64,
    note_off_alls: u64,
    rendered_frames: u64,
    resets: u64,
    programs: [Program; 16],
}

impl NullSynth {
    /// Creates a silent engine for `sample_rate` Hz.
    #[must_use]
    pub fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate,
            note_ons: 0,
            note_offs: 0,
            control_changes: 0,
            program_changes: 0,
            pitch_bends: 0,
            note_off_alls: 0,
            rendered_frames: 0,
            resets: 0,
            programs: [Program::ACOUSTIC_GRAND_PIANO; 16],
        }
    }

    /// Events accepted per kind (`note_ons`, `note_offs`, `control_changes`),
    /// rendered frames and resets — distinct accounting per ADR 0008.
    #[must_use]
    pub const fn counters(&self) -> (u64, u64, u64, u64, u64) {
        (
            self.note_ons,
            self.note_offs,
            self.control_changes,
            self.rendered_frames,
            self.resets,
        )
    }

    #[must_use]
    pub const fn program_changes(&self) -> u64 {
        self.program_changes
    }

    #[must_use]
    pub const fn pitch_bends(&self) -> u64 {
        self.pitch_bends
    }

    #[must_use]
    pub const fn note_off_alls(&self) -> u64 {
        self.note_off_alls
    }

    #[must_use]
    pub const fn channel_program(&self, channel: Channel) -> Program {
        self.programs[channel.as_usize()]
    }
}

impl SynthEngine for NullSynth {
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn note_on(&mut self, _channel: Channel, _note: Note, _velocity: Velocity) {
        self.note_ons += 1;
    }

    fn note_off(&mut self, _channel: Channel, _note: Note) {
        self.note_offs += 1;
    }

    fn control_change(&mut self, _channel: Channel, _controller: u8, _value: ControlValue) {
        self.control_changes += 1;
    }

    fn program_change(&mut self, channel: Channel, program: Program) {
        self.programs[channel.as_usize()] = program;
        self.program_changes += 1;
    }

    fn pitch_bend(&mut self, _channel: Channel, _value: PitchBend) {
        self.pitch_bends += 1;
    }

    fn note_off_all(&mut self, _mode: ReleaseMode) {
        self.note_off_alls += 1;
    }

    fn render(&mut self, out: &mut [f32], frames: usize) {
        debug_assert_eq!(
            out.len(),
            frames.saturating_mul(2),
            "interleaved L/R contract"
        );
        for sample in out.iter_mut().take(frames.saturating_mul(2)) {
            *sample = 0.0;
        }
        self.rendered_frames += frames as u64;
    }

    fn reset(&mut self) {
        self.programs = [Program::ACOUSTIC_GRAND_PIANO; 16];
        self.resets += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channel(v: u8) -> Channel {
        Channel::new(v).expect("test channel")
    }

    fn note(v: u8) -> Note {
        Note::new(v).expect("test note")
    }

    #[test]
    fn renders_exact_silence_and_counts_frames() {
        let mut synth = NullSynth::new(48_000);
        assert_eq!(synth.sample_rate(), 48_000);
        let mut out = [1.5_f32; 8];
        synth.render(&mut out, 4);
        assert!(out.iter().all(|s| *s == 0.0), "NullSynth renders silence");
        let (.., frames, _) = synth.counters();
        assert_eq!(frames, 4);
    }

    #[test]
    fn counters_distinguish_event_kinds() {
        let mut synth = NullSynth::new(48_000);
        synth.note_on(channel(0), note(60), Velocity::new(64).expect("valid"));
        synth.note_on(channel(0), note(62), Velocity::new(64).expect("valid"));
        synth.note_off(channel(0), note(60));
        synth.control_change(channel(0), 64, ControlValue::new(127).expect("valid"));
        synth.program_change(channel(0), Program::new(40).expect("valid"));
        synth.pitch_bend(channel(0), PitchBend::CENTER);
        synth.note_off_all(ReleaseMode::Natural);

        let (note_ons, note_offs, control_changes, _, _) = synth.counters();
        assert_eq!(note_ons, 2);
        assert_eq!(note_offs, 1);
        assert_eq!(control_changes, 1);
        assert_eq!(synth.program_changes(), 1);
        assert_eq!(synth.pitch_bends(), 1);
        assert_eq!(synth.note_off_alls(), 1);
        assert_eq!(
            synth.channel_program(channel(0)),
            Program::new(40).expect("valid")
        );

        synth.reset();
        let (.., resets) = synth.counters();
        assert_eq!(resets, 1);
        assert_eq!(
            synth.channel_program(channel(0)),
            Program::ACOUSTIC_GRAND_PIANO
        );
    }
}
