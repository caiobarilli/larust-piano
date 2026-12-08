use crate::clock::TimestampUs;
use crate::error::CoreError;

/// Validated MIDI 1.0 channel (`0..=15`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Channel(u8);

impl Channel {
    /// Standard General MIDI percussion channel (0-indexed channel 9 = MIDI ch 10).
    pub const PERCUSSION: Self = Self(9);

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

    #[must_use]
    pub const fn as_usize(self) -> usize {
        self.0 as usize
    }

    #[must_use]
    pub const fn is_percussion(self) -> bool {
        self.0 == Self::PERCUSSION.0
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

/// Validated General MIDI program number (`0..=127`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Program(u8);

impl Program {
    pub const ACOUSTIC_GRAND_PIANO: Self = Self(0);

    pub const fn new(value: u8) -> Result<Self, CoreError> {
        if value <= 127 {
            Ok(Self(value))
        } else {
            Err(CoreError::InvalidProgram(value))
        }
    }

    #[must_use]
    pub const fn as_u8(self) -> u8 {
        self.0
    }
}

/// Validated 14-bit MIDI pitch bend value (`0..=16383`, center `8192`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PitchBend(u16);

impl Default for PitchBend {
    fn default() -> Self {
        Self::CENTER
    }
}

impl PitchBend {
    pub const CENTER: Self = Self(8192);
    pub const MAX: u16 = 16_383;

    pub const fn new(value: u16) -> Result<Self, CoreError> {
        if value <= Self::MAX {
            Ok(Self(value))
        } else {
            Err(CoreError::InvalidPitchBend(value))
        }
    }

    pub const fn from_lsb_msb(lsb: u8, msb: u8) -> Result<Self, CoreError> {
        if lsb > 127 || msb > 127 {
            let combined = ((msb as u16) << 7) | (lsb as u16);
            return Err(CoreError::InvalidPitchBend(combined));
        }
        Ok(Self(((msb as u16) << 7) | (lsb as u16)))
    }

    #[must_use]
    pub const fn as_u16(self) -> u16 {
        self.0
    }

    #[must_use]
    pub const fn to_lsb_msb(self) -> (u8, u8) {
        ((self.0 & 0x7F) as u8, ((self.0 >> 7) & 0x7F) as u8)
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

/// Standard piano pedals and MIDI channel mode/control numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pedal {
    Sustain,
    Sostenuto,
    Soft,
}

impl Pedal {
    pub const CC_BANK_SELECT_MSB: u8 = 0;
    pub const CC_BANK_SELECT_LSB: u8 = 32;
    pub const CC_SUSTAIN: u8 = 64;
    pub const CC_SOSTENUTO: u8 = 66;
    pub const CC_SOFT: u8 = 67;
    pub const CC_ALL_SOUND_OFF: u8 = 120;
    pub const CC_RESET_ALL_CONTROLLERS: u8 = 121;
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
    ProgramChange {
        channel: Channel,
        program: Program,
    },
    PitchBend {
        channel: Channel,
        value: PitchBend,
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

    /// Parses a standard 2-byte (`0xC0`) or 3-byte (`0x80`/`0x90`/`0xB0`/`0xE0`) MIDI 1.0 message.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CoreError> {
        let Some(&status) = bytes.first() else {
            return Err(CoreError::InvalidMidiMessageLength {
                expected: 3,
                actual: 0,
            });
        };

        let kind = status & 0xF0;
        let channel = Channel::new(status & 0x0F)?;

        match kind {
            0xC0 => {
                if bytes.len() != 2 {
                    return Err(CoreError::InvalidMidiMessageLength {
                        expected: 2,
                        actual: bytes.len(),
                    });
                }
                Ok(Self::ProgramChange {
                    channel,
                    program: Program::new(bytes[1])?,
                })
            }
            0x80 | 0x90 | 0xB0 | 0xE0 => {
                if bytes.len() != 3 {
                    return Err(CoreError::InvalidMidiMessageLength {
                        expected: 3,
                        actual: bytes.len(),
                    });
                }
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
                    0xE0 => Ok(Self::PitchBend {
                        channel,
                        value: PitchBend::from_lsb_msb(bytes[1], bytes[2])?,
                    }),
                    _ => Err(CoreError::UnsupportedMidiStatus(status)),
                }
            }
            _ => Err(CoreError::UnsupportedMidiStatus(status)),
        }
    }

    /// Encodes the message into its MIDI 1.0 wire bytes plus exact byte length (`2` or `3`).
    #[must_use]
    pub const fn to_wire_bytes(self) -> ([u8; 3], usize) {
        match self {
            Self::ProgramChange { channel, program } => {
                ([0xC0 | channel.as_u8(), program.as_u8(), 0], 2)
            }
            other => (other.to_bytes(), 3),
        }
    }

    /// Encodes the message into a fixed 3-byte MIDI 1.0 buffer (`ProgramChange` pads byte 2 with 0).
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
            Self::ProgramChange { channel, program } => {
                [0xC0 | channel.as_u8(), program.as_u8(), 0]
            }
            Self::PitchBend { channel, value } => {
                let (lsb, msb) = value.to_lsb_msb();
                [0xE0 | channel.as_u8(), lsb, msb]
            }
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
        assert!(Channel::PERCUSSION.is_percussion());
        assert!(!Channel::new(0).unwrap().is_percussion());
        assert_eq!(Channel::new(16), Err(CoreError::InvalidChannel(16)));

        assert!(Note::new(0).is_ok());
        assert!(Note::new(127).is_ok());
        assert_eq!(Note::new(128), Err(CoreError::InvalidNote(128)));

        assert!(Velocity::new(127).is_ok());
        assert_eq!(Velocity::new(128), Err(CoreError::InvalidVelocity(128)));

        assert!(Program::new(127).is_ok());
        assert_eq!(Program::new(128), Err(CoreError::InvalidProgram(128)));

        assert_eq!(PitchBend::CENTER.to_lsb_msb(), (0, 64));
        assert_eq!(PitchBend::from_lsb_msb(0, 64), Ok(PitchBend::CENTER));
        assert!(PitchBend::new(16_384).is_err());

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
    fn round_trips_midi_bytes_including_program_change_and_pitch_bend() {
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
            MidiMessage::ProgramChange {
                channel: Channel::new(3).unwrap(),
                program: Program::new(40).unwrap(),
            },
            MidiMessage::PitchBend {
                channel: Channel::new(1).unwrap(),
                value: PitchBend::new(12_345).unwrap(),
            },
        ];

        for msg in messages {
            let (buf, len) = msg.to_wire_bytes();
            assert_eq!(MidiMessage::from_bytes(&buf[..len]), Ok(msg));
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
            Err(CoreError::InvalidMidiMessageLength {
                expected: 2,
                actual: 3
            })
        );
        assert_eq!(
            MidiMessage::from_bytes(&[0xD0, 10]),
            Err(CoreError::UnsupportedMidiStatus(0xD0))
        );
    }
}
