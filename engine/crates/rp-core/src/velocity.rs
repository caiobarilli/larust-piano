//! Velocity curves and opt-in minimum velocity floor (`ADR 0012` Décision 3).
//!
//! Guarantees:
//! - [`VelocityCurve::Neutral`] is the default and preserves strict identity
//!   (`v_out == v_in` for every `0..=127`) when `min_velocity == 0`.
//! - Any minimum velocity floor (`min_velocity > 0`, e.g. to bypass `rustysynth`'s
//!   `NON_AUDIBLE = 1e-3` cutoff on very soft strokes) is **explicit, opt-in, and
//!   strictly separated** from [`VelocityCurve::Neutral`].
//! - `velocity == 0` always maps to `0` so MIDI 1.0 `NoteOn(vel=0)` normalization
//!   to `NoteOff` is never broken.
//! - [`SharedVelocityConfig`] packs curve + floor into one `AtomicU16` for
//!   wait-free, zero-allocation synchronization between the audio thread and UI
//!   [`crate::PianoState`].

use std::sync::atomic::{AtomicU16, Ordering};

use crate::midi::{MidiEvent, MidiMessage, Velocity};

/// Maximum configurable opt-in minimum velocity floor (`1..=64`; `0` disables floor).
pub const MAX_VELOCITY_FLOOR: u8 = 64;

/// Selectable MIDI velocity response curve (`ADR 0012` Décision 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VelocityCurve {
    /// Strict identity: `v_out == v_in` for all `0..=127` (default).
    #[default]
    Neutral,
    /// Concave response curve (`gamma = 0.72`) tuned for short-throw mini-key
    /// development controllers (e.g. AKAI MPK Mini), lifting soft/medium strokes
    /// while preserving `0 -> 0`, `127 -> 127`, and monotonic non-decreasing
    /// integer quantization (`v1 < v2 => map(v1) <= map(v2)`).
    MiniKeys,
}

impl VelocityCurve {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Neutral => "Neutral",
            Self::MiniKeys => "Mini-Keys",
        }
    }

    #[must_use]
    pub const fn to_u8(self) -> u8 {
        match self {
            Self::Neutral => 0,
            Self::MiniKeys => 1,
        }
    }

    #[must_use]
    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            1 => Self::MiniKeys,
            _ => Self::Neutral,
        }
    }

    /// Maps a raw MIDI velocity (`0..=127`) according to the curve only (no floor).
    #[must_use]
    pub fn map_raw(self, raw: u8) -> u8 {
        let clamped = raw.min(127);
        if clamped == 0 {
            return 0;
        }
        match self {
            Self::Neutral => clamped,
            Self::MiniKeys => {
                if clamped == 127 {
                    return 127;
                }
                let norm = f64::from(clamped) / 127.0;
                let shaped = norm.powf(0.72);
                (shaped * 127.0).round().clamp(1.0, 127.0) as u8
            }
        }
    }
}

/// Complete velocity shaping configuration: selectable curve + separate opt-in floor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VelocityConfig {
    pub curve: VelocityCurve,
    /// Opt-in minimum velocity floor (`0` = disabled; `1..=64` clamps non-zero
    /// `NoteOn` velocities to at least this value).
    pub min_velocity: u8,
}

impl VelocityConfig {
    #[must_use]
    pub const fn new(curve: VelocityCurve, min_velocity: u8) -> Self {
        let floor = if min_velocity > MAX_VELOCITY_FLOOR {
            MAX_VELOCITY_FLOOR
        } else {
            min_velocity
        };
        Self {
            curve,
            min_velocity: floor,
        }
    }

    /// Maps a validated [`Velocity`], preserving `0 -> 0` for MIDI `NoteOff` semantics.
    #[must_use]
    pub fn map_velocity(self, velocity: Velocity) -> Velocity {
        if velocity.is_zero() {
            return velocity;
        }
        let curved = self.curve.map_raw(velocity.as_u8());
        let final_raw = if self.min_velocity > 0 {
            curved.max(self.min_velocity.min(MAX_VELOCITY_FLOOR))
        } else {
            curved
        };
        Velocity::new(final_raw).unwrap_or(velocity)
    }

    /// Applies the velocity configuration to `NoteOn` messages with `velocity > 0`.
    #[must_use]
    pub fn map_message(self, message: MidiMessage) -> MidiMessage {
        match message {
            MidiMessage::NoteOn {
                channel,
                note,
                velocity,
            } if !velocity.is_zero() => MidiMessage::NoteOn {
                channel,
                note,
                velocity: self.map_velocity(velocity),
            },
            other => other,
        }
    }

    /// Applies the velocity configuration to a timestamped [`MidiEvent`].
    #[must_use]
    pub fn map_event(self, event: MidiEvent) -> MidiEvent {
        MidiEvent::new(event.timestamp_us, self.map_message(event.message))
    }

    const fn pack(self) -> u16 {
        ((self.curve.to_u8() as u16) << 8) | (self.min_velocity as u16)
    }

    const fn unpack(bits: u16) -> Self {
        let curve = VelocityCurve::from_u8((bits >> 8) as u8);
        let floor = (bits & 0xFF) as u8;
        Self::new(curve, floor)
    }
}

/// Wait-free, zero-allocation atomic handle for [`VelocityConfig`] shared between
/// the UI (`PianoState`) and the real-time audio thread (`SynthEngine`).
#[derive(Debug)]
pub struct SharedVelocityConfig {
    packed: AtomicU16,
}

impl Default for SharedVelocityConfig {
    fn default() -> Self {
        Self::new(VelocityConfig::default())
    }
}

impl SharedVelocityConfig {
    #[must_use]
    pub const fn new(config: VelocityConfig) -> Self {
        Self {
            packed: AtomicU16::new(config.pack()),
        }
    }

    /// Wait-free load suitable for RT audio callbacks.
    #[inline]
    #[must_use]
    pub fn load(&self) -> VelocityConfig {
        VelocityConfig::unpack(self.packed.load(Ordering::Acquire))
    }

    /// Wait-free store called from UI controls.
    #[inline]
    pub fn store(&self, config: VelocityConfig) {
        self.packed.store(
            VelocityConfig::new(config.curve, config.min_velocity).pack(),
            Ordering::Release,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::midi::{Channel, Note};

    #[test]
    fn neutral_curve_is_strict_identity_for_all_midi_velocities() {
        let cfg = VelocityConfig::default();
        assert_eq!(cfg.curve, VelocityCurve::Neutral);
        assert_eq!(cfg.min_velocity, 0);
        for raw in 0_u8..=127 {
            let v = Velocity::new(raw).unwrap();
            assert_eq!(
                cfg.map_velocity(v).as_u8(),
                raw,
                "Neutral must preserve exact identity for velocity {raw}"
            );
        }
    }

    #[test]
    fn minikeys_curve_is_monotonic_non_decreasing_and_lifts_soft_strokes() {
        let cfg = VelocityConfig::new(VelocityCurve::MiniKeys, 0);
        assert_eq!(cfg.map_velocity(Velocity::new(0).unwrap()).as_u8(), 0);
        assert_eq!(cfg.map_velocity(Velocity::new(127).unwrap()).as_u8(), 127);

        let mut prev = 0_u8;
        for raw in 1_u8..=127 {
            let out = cfg.map_velocity(Velocity::new(raw).unwrap()).as_u8();
            assert!(
                out >= prev,
                "MiniKeys must be monotonic non-decreasing: v={raw} gave {out} < prev {prev}"
            );
            assert!(
                out >= raw,
                "MiniKeys concave lift must not attenuate v={raw} (got {out})"
            );
            prev = out;
        }
        assert!(cfg.map_velocity(Velocity::new(64).unwrap()).as_u8() > 64);
    }

    #[test]
    fn opt_in_velocity_floor_is_separate_and_preserves_zero_note_off() {
        let cfg = VelocityConfig::new(VelocityCurve::Neutral, 16);
        assert_eq!(cfg.map_velocity(Velocity::new(0).unwrap()).as_u8(), 0);
        assert_eq!(cfg.map_velocity(Velocity::new(1).unwrap()).as_u8(), 16);
        assert_eq!(cfg.map_velocity(Velocity::new(15).unwrap()).as_u8(), 16);
        assert_eq!(cfg.map_velocity(Velocity::new(16).unwrap()).as_u8(), 16);
        assert_eq!(cfg.map_velocity(Velocity::new(64).unwrap()).as_u8(), 64);
        assert_eq!(cfg.map_velocity(Velocity::new(127).unwrap()).as_u8(), 127);

        // Zero-velocity NoteOn stays 0 so MIDI NoteOff semantics remain intact.
        let ch0 = Channel::new(0).unwrap();
        let c4 = Note::new(60).unwrap();
        let msg = MidiMessage::NoteOn {
            channel: ch0,
            note: c4,
            velocity: Velocity::new(0).unwrap(),
        };
        assert_eq!(cfg.map_message(msg), msg);
    }

    #[test]
    fn shared_velocity_config_round_trips_atomically() {
        let shared = SharedVelocityConfig::default();
        assert_eq!(shared.load(), VelocityConfig::default());

        let next = VelocityConfig::new(VelocityCurve::MiniKeys, 12);
        shared.store(next);
        assert_eq!(shared.load(), next);
    }
}
