use std::sync::Arc;

use midir::{Ignore, MidiInput, MidiInputConnection};
use rp_core::{Clock, MidiEvent};

use crate::inbound::{self, InboundConsumer, InboundProducer, MidiStats};
use crate::{MidiBackend, MidiError, MidiPortInfo};

const DEFAULT_CAPACITY: usize = 2048;

/// Cross-platform physical MIDI backend powered by `midir` (ALSA/CoreMIDI/WinMM).
pub struct MidirBackend<C: Clock + 'static> {
    clock: Arc<C>,
    capacity: usize,
    connection: Option<MidiInputConnection<InboundProducer<Arc<C>>>>,
    consumer: Option<InboundConsumer>,
    last_stats: MidiStats,
}

impl<C: Clock + 'static> MidirBackend<C> {
    #[must_use]
    pub fn new(clock: C) -> Self {
        Self::with_capacity(clock, DEFAULT_CAPACITY)
    }

    #[must_use]
    pub fn with_capacity(clock: C, capacity: usize) -> Self {
        Self {
            clock: Arc::new(clock),
            capacity: capacity.max(1),
            connection: None,
            consumer: None,
            last_stats: MidiStats::default(),
        }
    }

    #[must_use]
    pub fn stats(&self) -> MidiStats {
        self.consumer
            .as_ref()
            .map_or(self.last_stats, InboundConsumer::stats)
    }
}

impl<C: Clock + 'static> MidiBackend for MidirBackend<C> {
    fn list_input_ports(&self) -> Result<Vec<MidiPortInfo>, MidiError> {
        let midi_in = MidiInput::new("la-rust-piano-enum")
            .map_err(|err| MidiError::Backend(err.to_string()))?;
        let mut ports = Vec::new();
        for (idx, port) in midi_in.ports().iter().enumerate() {
            let name = midi_in
                .port_name(port)
                .unwrap_or_else(|_| format!("Unknown MIDI Port {idx}"));
            ports.push(MidiPortInfo {
                id: idx.to_string(),
                name,
            });
        }
        Ok(ports)
    }

    fn open_input(&mut self, port_id: &str) -> Result<(), MidiError> {
        if self.connection.is_some() {
            return Err(MidiError::AlreadyConnected);
        }

        let mut midi_in = MidiInput::new("la-rust-piano-in")
            .map_err(|err| MidiError::Backend(err.to_string()))?;
        midi_in.ignore(Ignore::SysexAndTime);

        let ports = midi_in.ports();
        let target = if let Ok(index) = port_id.parse::<usize>() {
            ports.get(index)
        } else {
            ports.iter().find(|p| {
                midi_in
                    .port_name(p)
                    .map(|name| name == port_id || name.contains(port_id))
                    .unwrap_or(false)
            })
        }
        .ok_or_else(|| MidiError::PortNotFound(port_id.to_string()))?;

        let (producer, consumer) = inbound::bounded_channel(Arc::clone(&self.clock), self.capacity);
        let connection = midi_in
            .connect(
                target,
                "la-rust-piano-input",
                move |_midir_ts_us, bytes, prod| {
                    prod.ingest_raw_bytes(bytes);
                },
                producer,
            )
            .map_err(|err| MidiError::Backend(err.to_string()))?;

        self.connection = Some(connection);
        self.consumer = Some(consumer);
        Ok(())
    }

    fn close_input(&mut self) -> Result<(), MidiError> {
        if self.connection.is_none() {
            return Err(MidiError::NotConnected);
        }
        if let Some(consumer) = self.consumer.take() {
            self.last_stats = consumer.stats();
        }
        if let Some(conn) = self.connection.take() {
            let _ = conn.close();
        }
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.connection.is_some() && self.consumer.as_ref().is_some_and(|c| !c.is_disconnected())
    }

    fn poll_event(&mut self) -> Result<Option<MidiEvent>, MidiError> {
        let Some(consumer) = self.consumer.as_mut() else {
            return Err(MidiError::NotConnected);
        };
        consumer.poll_event()
    }
}
