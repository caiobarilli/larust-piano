//! `SynthEngine` contract (`ADR 0008` D-R05.2, evolved for M2/R06 per `ADR 0011`).

use rp_core::{Channel, ControlValue, Note, PitchBend, Program, Velocity};

/// How `SynthEngine::note_off_all` silences currently sounding voices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseMode {
    /// Release voices naturally through their release envelope (e.g., pause).
    Natural,
    /// Cut all active voices immediately without release tail (hard panic).
    Immediate,
}

/// Audio-rate synthesis engine (M2).
///
/// Real-time contract (`D-R05.2`, `ADR 0011`):
/// - the instance is owned EXCLUSIVELY by the audio thread ([`Send`], not
///   [`Sync`]); the input thread reaches it only through the SPSC ring
///   (`rp-midi::spsc`), never through `&mut`;
/// - [`SynthEngine::render`] and MIDI event methods must not allocate,
///   acquire locks, or make syscalls; `render` is O(frames);
/// - MIDI events enter ONLY through the methods below, called from the audio
///   thread after draining the ring in the same callback.
pub trait SynthEngine: Send {
    /// Sample rate this engine was configured for, in Hz.
    fn sample_rate(&self) -> u32;

    /// Starts (or re-triggers) a voice.
    fn note_on(&mut self, channel: Channel, note: Note, velocity: Velocity);

    /// Releases a voice.
    fn note_off(&mut self, channel: Channel, note: Note);

    /// Applies a control change (sustain, sostenuto, soft, volume, panic CCs…).
    fn control_change(&mut self, channel: Channel, controller: u8, value: ControlValue);

    /// Selects a General MIDI 1 program (`0..=127`) on `channel`.
    fn program_change(&mut self, channel: Channel, program: Program);

    /// Applies a 14-bit pitch bend (`0..=16383`, center `8192`) on `channel`.
    fn pitch_bend(&mut self, channel: Channel, value: PitchBend);

    /// Silences all sounding voices without wiping selected channel programs.
    fn note_off_all(&mut self, mode: ReleaseMode);

    /// Renders exactly `frames` interleaved stereo frames into `out`
    /// (`out.len() == frames * 2`; L/R interleaved). Consumes the events
    /// already delivered and produces samples; silence (zeros) when nothing
    /// is sounding.
    fn render(&mut self, out: &mut [f32], frames: usize);

    /// Drops every voice and clears all controller and program state.
    fn reset(&mut self);
}
