pub mod error;
pub mod inbound;
pub mod loopback;
#[cfg(feature = "physical-midi")]
pub mod midir_backend;
pub mod spsc;
pub mod velocity_profile;

pub use error::MidiError;
pub use inbound::MidiStats;
pub use loopback::LoopbackBackend;
#[cfg(feature = "physical-midi")]
pub use midir_backend::{MidirBackend, MidirDirectInput};
pub use spsc::{RingStats, SpscConsumer, SpscProducer};
pub use velocity_profile::{DynamicLevel, VelocityCollector, VelocityProfileSummary};

use rp_core::MidiEvent;

/// Metadata identifying a MIDI input port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MidiPortInfo {
    pub id: String,
    pub name: String,
}

/// Abstract MIDI input backend (`loopback` headless; `midir` under `physical-midi`).
pub trait MidiBackend {
    fn list_input_ports(&self) -> Result<Vec<MidiPortInfo>, MidiError>;
    fn open_input(&mut self, port_id: &str) -> Result<(), MidiError>;
    fn close_input(&mut self) -> Result<(), MidiError>;
    fn is_connected(&self) -> bool;
    fn poll_event(&mut self) -> Result<Option<MidiEvent>, MidiError>;

    /// Drains all currently ready events in deterministic order.
    fn drain_events(&mut self) -> Result<Vec<MidiEvent>, MidiError> {
        let mut events = Vec::new();
        while let Some(event) = self.poll_event()? {
            events.push(event);
        }
        Ok(events)
    }
}
