pub mod error;
pub mod loopback;

pub use error::MidiError;
pub use loopback::LoopbackBackend;

use rp_core::MidiEvent;

/// Metadata identifying a MIDI input port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MidiPortInfo {
    pub id: String,
    pub name: String,
}

/// Abstract MIDI input backend (`loopback` in M0/R01; OS backend in R02).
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
