use std::fmt;

/// Domain errors produced by `rp-core`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    InvalidChannel(u8),
    InvalidNote(u8),
    InvalidVelocity(u8),
    InvalidProgram(u8),
    InvalidPitchBend(u16),
    InvalidController(u8),
    InvalidControlValue(u8),
    InvalidMidiMessageLength { expected: usize, actual: usize },
    UnsupportedMidiStatus(u8),
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidChannel(v) => write!(f, "invalid MIDI channel {v}: expected 0..=15"),
            Self::InvalidNote(v) => write!(f, "invalid MIDI note {v}: expected 0..=127"),
            Self::InvalidVelocity(v) => write!(f, "invalid MIDI velocity {v}: expected 0..=127"),
            Self::InvalidProgram(v) => write!(f, "invalid GM program {v}: expected 0..=127"),
            Self::InvalidPitchBend(v) => {
                write!(f, "invalid MIDI pitch bend {v}: expected 0..=16383")
            }
            Self::InvalidController(v) => {
                write!(f, "invalid MIDI controller {v}: expected 0..=127")
            }
            Self::InvalidControlValue(v) => {
                write!(f, "invalid MIDI control value {v}: expected 0..=127")
            }
            Self::InvalidMidiMessageLength { expected, actual } => write!(
                f,
                "invalid MIDI message length: expected {expected} bytes, got {actual}"
            ),
            Self::UnsupportedMidiStatus(status) => {
                write!(f, "unsupported MIDI status byte: 0x{status:02X}")
            }
        }
    }
}

impl std::error::Error for CoreError {}
