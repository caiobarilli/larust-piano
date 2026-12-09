use std::sync::{Arc, Mutex, mpsc};

use midir::{Ignore, MidiInput, MidiInputConnection};
use rp_core::{Clock, MidiEvent, MidiMessage, MonotonicClock};

use crate::inbound::{self, InboundConsumer, InboundProducer, MidiStats};
use crate::spsc::SpscProducer;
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

struct DirectCallbackState {
    producer: Option<SpscProducer>,
    return_slot: Arc<Mutex<Option<SpscProducer>>>,
    clock: MonotonicClock,
    epoch: u64,
    ui_tx: Option<mpsc::SyncSender<(u64, MidiEvent)>>,
    on_event: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl Drop for DirectCallbackState {
    fn drop(&mut self) {
        if let (Some(prod), Ok(mut slot)) = (self.producer.take(), self.return_slot.lock()) {
            *slot = Some(prod);
        }
    }
}

/// Direct `midir` callback -> wait-free [`SpscProducer`] connection (`ADR 0012` Inc. 2).
///
/// Eliminates both the intermediate `mpsc` queue before audio and the `500 us`
/// polling thread. Owns the [`SpscProducer`] for the lifetime of the connection
/// and returns it cleanly on [`Self::close`] or on open failure, preserving
/// persistent producer ownership across port switches and reconnects.
pub struct MidirDirectInput {
    connection: MidiInputConnection<DirectCallbackState>,
}

impl MidirDirectInput {
    /// Lists all currently available OS MIDI input ports.
    pub fn list_input_ports() -> Result<Vec<MidiPortInfo>, MidiError> {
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

    /// Opens `port_id` and pushes parsed `MidiEvent`s directly into `producer`
    /// from the `midir` OS callback thread (wait-free O(1), zero sleep).
    ///
    /// On failure, returns `(MidiError, producer)` so the caller retains ownership
    /// of the audio ring producer.
    pub fn open(
        port_id: &str,
        producer: SpscProducer,
        clock: MonotonicClock,
        epoch: u64,
        ui_tx: Option<mpsc::SyncSender<(u64, MidiEvent)>>,
        on_event: Option<Arc<dyn Fn() + Send + Sync>>,
    ) -> Result<Self, (MidiError, SpscProducer)> {
        let mut midi_in = match MidiInput::new("la-rust-piano-direct-in") {
            Ok(m) => m,
            Err(err) => return Err((MidiError::Backend(err.to_string()), producer)),
        };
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
        };
        let Some(target) = target else {
            return Err((MidiError::PortNotFound(port_id.to_string()), producer));
        };

        let return_slot = Arc::new(Mutex::new(None));
        let state = DirectCallbackState {
            producer: Some(producer),
            return_slot: Arc::clone(&return_slot),
            clock,
            epoch,
            ui_tx,
            on_event,
        };

        match midi_in.connect(
            target,
            "la-rust-piano-direct-input",
            move |_midir_ts_us, bytes, st| {
                if let (Some(prod), Ok(message)) =
                    (st.producer.as_ref(), MidiMessage::from_bytes(bytes))
                {
                    let event = MidiEvent::new(st.clock.now_us(), message);
                    let _ = prod.push(event);
                    if let Some(ref tx) = st.ui_tx {
                        let _ = tx.try_send((st.epoch, event));
                    }
                    if let Some(ref wake) = st.on_event {
                        wake();
                    }
                }
            },
            state,
        ) {
            Ok(connection) => Ok(Self { connection }),
            Err(err) => {
                let msg = err.to_string();
                drop(err);
                let returned_producer = return_slot
                    .lock()
                    .ok()
                    .and_then(|mut g| g.take())
                    .expect("producer returned on midir connect failure");
                Err((MidiError::Backend(msg), returned_producer))
            }
        }
    }

    /// Closes the OS MIDI connection and returns the [`SpscProducer`] intact.
    #[must_use]
    pub fn close(self) -> SpscProducer {
        let (_midi_in, mut state) = self.connection.close();
        state
            .producer
            .take()
            .expect("producer present in active MidirDirectInput")
    }
}
