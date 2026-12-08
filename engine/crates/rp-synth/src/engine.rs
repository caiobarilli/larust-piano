//! `SynthEngine` contract (ADR 0008, D-R05.2).

use rp_core::{Channel, ControlValue, Note, Velocity};

/// Audio-rate synthesis engine (M2).
///
/// Real-time contract (`D-R05.2`):
/// - the instance is owned EXCLUSIVELY by the audio thread ([`Send`], not
///   [`Sync`]); the input thread reaches it only through the SPSC ring
///   (`rp-midi::spsc`), never through `&mut`;
/// - [`SynthEngine::render`] must not allocate, acquire locks, make syscalls
///   and must be O(frames);
/// - MIDI events enter ONLY through the methods below, called from the audio
///   thread after draining the ring in the same callback.
pub trait SynthEngine: Send {
    /// Sample rate this engine was configured for, in Hz.
    fn sample_rate(&self) -> u32;

    /// Starts (or re-triggers) a voice.
    fn note_on(&mut self, channel: Channel, note: Note, velocity: Velocity);

    /// Releases a voice (velocity is release velocity, if the backend uses it).
    fn note_off(&mut self, channel: Channel, note: Note);

    /// Applies a control change (sustain, sostenuto, volume, program select…).
    fn control_change(&mut self, channel: Channel, controller: u8, value: ControlValue);

    /// Renders exactly `frames` interleaved stereo frames into `out`
    /// (`out.len() == frames * 2`; L/R interleaved). Consumes the events
    /// already delivered and produces samples; silence (zeros) when nothing
    /// is sounding.
    fn render(&mut self, out: &mut [f32], frames: usize);

    /// Drops every voice and clears controller state (deterministic silence).
    fn reset(&mut self);
}
