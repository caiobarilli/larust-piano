use crate::clock::TimestampUs;
use crate::error::CoreError;

/// Validated MIDI 1.0 channel (`0..=15`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Channel(u8);

impl Channel {
    pub const fn new(value: u8) -> Result<Self, CoreError> {
        if value <= 15 {
            Ok(Self(value))
        } else {
            Err(CoreError::InvalidChannel(value))
        }
    }

    #[must_use]
    pub const fn as_u8(self) -> u8 {
        self.0
    }
}

/// Validated MIDI note number (`0..=127`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Note(u8);

impl Note {
    pub const fn new(value: u8) -> Result<Self, CoreError> {
        if value <= 127 {
            Ok(Self(value))
        } else {
            Err(CoreError::InvalidNote(value))
        }
    }

    #[must_use]
    pub const fn as_u8(self) -> u8 {
        self.0
    }

    #[must_use]
    pub const fn as_usize(self) -> usize {
        self.0 as usize
    }
}

/// Validated MIDI velocity (`0..=127`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Velocity(u8);

impl Velocity {
    pub const fn new(value: u8) -> Result<Self, CoreError> {
        if value <= 127 {
            Ok(Self(value))
        } else {
            Err(CoreError::InvalidVelocity(value))
        }
    }

    #[must_use]
    pub const fn as_u8(self) -> u8 {
        self.0
    }

    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }
}

/// Validated MIDI Control Change value (`0..=127`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ControlValue(u8);

impl ControlValue {
    pub const fn new(value: u8) -> Result<Self, CoreError> {
        if value <= 127 {
            Ok(Self(value))
        } else {
            Err(CoreError::InvalidControlValue(value))
        }
    }

    #[must_use]
    pub const fn as_u8(self) -> u8 {
        self.0
    }

    /// Standard MIDI 1.0 switch pedal threshold: `>= 64` is pressed.
    #[must_use]
    pub const fn is_pressed(self) -> bool {
        self.0 >= 64
    }
}

/// Standard piano pedals represented by MIDI Control Change numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pedal {
    Sustain,
    Sostenuto,
    Soft,
}

impl Pedal {
    pub const CC_SUSTAIN: u8 = 64;
    pub const CC_SOSTENUTO: u8 = 66;
    pub const CC_SOFT: u8 = 67;
    pub const CC_ALL_SOUND_OFF: u8 = 120;
    pub const CC_ALL_NOTES_OFF: u8 = 123;

    #[must_use]
    pub const fn from_cc(controller: u8) -> Option<Self> {
        match controller {
            Self::CC_SUSTAIN => Some(Self::Sustain),
            Self::CC_SOSTENUTO => Some(Self::Sostenuto),
            Self::CC_SOFT => Some(Self::Soft),
            _ => None,
        }
    }

    #[must_use]
    pub const fn cc_number(self) -> u8 {
        match self {
            Self::Sustain => Self::CC_SUSTAIN,
            Self::Sostenuto => Self::CC_SOSTENUTO,
            Self::Soft => Self::CC_SOFT,
        }
    }
}

/// Core MIDI messages handled by the musical engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MidiMessage {
    NoteOn {
        channel: Channel,
        note: Note,
        velocity: Velocity,
    },
    NoteOff {
        channel: Channel,
        note: Note,
        velocity: Velocity,
    },
    ControlChange {
        channel: Channel,
        controller: u8,
        value: ControlValue,
    },
}

impl MidiMessage {
    /// Normalizes `NoteOn` with `velocity == 0` into `NoteOff` per MIDI 1.0 spec.
    #[must_use]
    pub const fn normalize(self) -> Self {
        match self {
            Self::NoteOn {
                channel,
                note,
                velocity,
            } if velocity.is_zero() => Self::NoteOff {
                channel,
                note,
                velocity,
            },
            other => other,
        }
    }

    /// Parses a standard 3-byte MIDI 1.0 channel voice message.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CoreError> {
        if bytes.len() != 3 {
            return Err(CoreError::InvalidMidiMessageLength {
                expected: 3,
                actual: bytes.len(),
            });
        }

        let status = bytes[0];
        let kind = status & 0xF0;
        let channel = Channel::new(status & 0x0F)?;

        match kind {
            0x80 => Ok(Self::NoteOff {
                channel,
                note: Note::new(bytes[1])?,
                velocity: Velocity::new(bytes[2])?,
            }),
            0x90 => Ok(Self::NoteOn {
                channel,
                note: Note::new(bytes[1])?,
                velocity: Velocity::new(bytes[2])?,
            }),
            0xB0 => {
                let controller = bytes[1];
                if controller > 127 {
                    return Err(CoreError::InvalidController(controller));
                }
                Ok(Self::ControlChange {
                    channel,
                    controller,
                    value: ControlValue::new(bytes[2])?,
                })
            }
            _ => Err(CoreError::UnsupportedMidiStatus(status)),
        }
    }

    /// Encodes the message into its 3-byte MIDI 1.0 wire representation.
    #[must_use]
    pub const fn to_bytes(self) -> [u8; 3] {
        match self {
            Self::NoteOff {
                channel,
                note,
                velocity,
            } => [0x80 | channel.as_u8(), note.as_u8(), velocity.as_u8()],
            Self::NoteOn {
                channel,
                note,
                velocity,
            } => [0x90 | channel.as_u8(), note.as_u8(), velocity.as_u8()],
            Self::ControlChange {
                channel,
                controller,
                value,
            } => [0xB0 | channel.as_u8(), controller, value.as_u8()],
        }
    }
}

/// Timestamped MIDI event flowing through the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MidiEvent {
    pub timestamp_us: TimestampUs,
    pub message: MidiMessage,
}

impl MidiEvent {
    #[must_use]
    pub const fn new(timestamp_us: TimestampUs, message: MidiMessage) -> Self {
        Self {
            timestamp_us,
            message,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_midi_value_bounds() {
        assert!(Channel::new(0).is_ok());
        assert!(Channel::new(15).is_ok());
        assert_eq!(Channel::new(16), Err(CoreError::InvalidChannel(16)));

        assert!(Note::new(0).is_ok());
        assert!(Note::new(127).is_ok());
        assert_eq!(Note::new(128), Err(CoreError::InvalidNote(128)));

        assert!(Velocity::new(127).is_ok());
        assert_eq!(Velocity::new(128), Err(CoreError::InvalidVelocity(128)));

        assert!(!ControlValue::new(63).unwrap().is_pressed());
        assert!(ControlValue::new(64).unwrap().is_pressed());
        assert_eq!(
            ControlValue::new(128),
            Err(CoreError::InvalidControlValue(128))
        );
    }

    #[test]
    fn normalizes_zero_velocity_note_on_to_note_off() {
        let msg = MidiMessage::NoteOn {
            channel: Channel::new(0).unwrap(),
            note: Note::new(60).unwrap(),
            velocity: Velocity::new(0).unwrap(),
        };

        assert_eq!(
            msg.normalize(),
            MidiMessage::NoteOff {
                channel: Channel::new(0).unwrap(),
                note: Note::new(60).unwrap(),
                velocity: Velocity::new(0).unwrap(),
            }
        );
    }

    #[test]
    fn round_trips_midi_bytes() {
        let messages = [
            MidiMessage::NoteOn {
                channel: Channel::new(2).unwrap(),
                note: Note::new(60).unwrap(),
                velocity: Velocity::new(100).unwrap(),
            },
            MidiMessage::NoteOff {
                channel: Channel::new(2).unwrap(),
                note: Note::new(60).unwrap(),
                velocity: Velocity::new(0).unwrap(),
            },
            MidiMessage::ControlChange {
                channel: Channel::new(0).unwrap(),
                controller: Pedal::CC_SUSTAIN,
                value: ControlValue::new(127).unwrap(),
            },
        ];

        for msg in messages {
            let encoded = msg.to_bytes();
            assert_eq!(MidiMessage::from_bytes(&encoded), Ok(msg));
        }

        assert_eq!(
            MidiMessage::from_bytes(&[0x90, 60]),
            Err(CoreError::InvalidMidiMessageLength {
                expected: 3,
                actual: 2
            })
        );
        assert_eq!(
            MidiMessage::from_bytes(&[0xC0, 1, 0]),
            Err(CoreError::UnsupportedMidiStatus(0xC0))
        );
    }
}
