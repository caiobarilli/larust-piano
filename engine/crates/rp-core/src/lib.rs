pub mod clock;
pub mod error;
pub mod gm;
pub mod midi;
pub mod state;
pub mod velocity;

pub use clock::{Clock, FakeClock, MonotonicClock, TimestampUs};
pub use error::CoreError;
pub use gm::{GM1_PROGRAM_NAMES, GmFamily, program_name};
pub use midi::{
    Channel, ControlValue, MidiEvent, MidiMessage, Note, Pedal, PitchBend, Program, Velocity,
};
pub use state::{ActiveChord, PedalState, PedalValues, PianoState};
pub use velocity::{MAX_VELOCITY_FLOOR, SharedVelocityConfig, VelocityConfig, VelocityCurve};
