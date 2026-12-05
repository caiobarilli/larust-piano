use std::fmt;

use rp_core::CoreError;

/// Explicit errors returned by `MidiBackend` implementations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MidiError {
    PortNotFound(String),
    AlreadyConnected,
    NotConnected,
    QueueFull { capacity: usize },
    InvalidMessage(CoreError),
    Backend(String),
}

impl fmt::Display for MidiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PortNotFound(id) => write!(f, "MIDI input port not found: {id}"),
            Self::AlreadyConnected => write!(f, "MIDI input port is already connected"),
            Self::NotConnected => write!(f, "MIDI input port is not connected"),
            Self::QueueFull { capacity } => {
                write!(f, "MIDI queue full (capacity: {capacity})")
            }
            Self::InvalidMessage(err) => write!(f, "invalid MIDI message: {err}"),
            Self::Backend(msg) => write!(f, "MIDI backend error: {msg}"),
        }
    }
}

impl std::error::Error for MidiError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidMessage(err) => Some(err),
            _ => None,
        }
    }
}

impl From<CoreError> for MidiError {
    fn from(value: CoreError) -> Self {
        Self::InvalidMessage(value)
    }
}
