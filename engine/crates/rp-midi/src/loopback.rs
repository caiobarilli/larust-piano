use std::collections::VecDeque;

use rp_core::{Clock, MidiEvent, MidiMessage};

use crate::{MidiBackend, MidiError, MidiPortInfo};

const DEFAULT_CAPACITY: usize = 1024;
pub const DEFAULT_LOOPBACK_PORT_ID: &str = "loopback-0";
pub const DEFAULT_LOOPBACK_PORT_NAME: &str = "Loopback Virtual MIDI";

/// Deterministic in-memory MIDI backend for tests and headless CI.
///
/// Events scheduled with future timestamps are held until `clock.now_us()`
/// reaches or surpasses `event.timestamp_us`.
#[derive(Debug)]
pub struct LoopbackBackend<C: Clock> {
    clock: C,
    ports: Vec<MidiPortInfo>,
    connected_port: Option<String>,
    queue: VecDeque<MidiEvent>,
    capacity: usize,
}

impl<C: Clock> LoopbackBackend<C> {
    #[must_use]
    pub fn new(clock: C) -> Self {
        Self::with_capacity(clock, DEFAULT_CAPACITY)
    }

    #[must_use]
    pub fn with_capacity(clock: C, capacity: usize) -> Self {
        Self {
            clock,
            ports: vec![MidiPortInfo {
                id: DEFAULT_LOOPBACK_PORT_ID.to_string(),
                name: DEFAULT_LOOPBACK_PORT_NAME.to_string(),
            }],
            connected_port: None,
            queue: VecDeque::with_capacity(capacity.min(DEFAULT_CAPACITY)),
            capacity,
        }
    }

    /// Pushes a MIDI message stamped with the current clock time.
    pub fn push_message(&mut self, message: MidiMessage) -> Result<(), MidiError> {
        let event = MidiEvent::new(self.clock.now_us(), message);
        self.push_event(event)
    }

    /// Pushes raw 3-byte MIDI 1.0 data stamped with the current clock time.
    pub fn push_raw_bytes(&mut self, bytes: &[u8]) -> Result<(), MidiError> {
        let message = MidiMessage::from_bytes(bytes)?;
        self.push_message(message)
    }

    /// Pushes a pre-timestamped event, keeping the queue bounded and time-ordered.
    pub fn push_event(&mut self, event: MidiEvent) -> Result<(), MidiError> {
        if self.queue.len() >= self.capacity {
            return Err(MidiError::QueueFull {
                capacity: self.capacity,
            });
        }

        // Fast path: monotonic append preserves FIFO order for equal timestamps.
        if self
            .queue
            .back()
            .is_none_or(|last| last.timestamp_us <= event.timestamp_us)
        {
            self.queue.push_back(event);
            return Ok(());
        }

        // Slow path: stable insertion by timestamp for out-of-order test scripts.
        let pos = self
            .queue
            .iter()
            .position(|existing| existing.timestamp_us > event.timestamp_us)
            .unwrap_or(self.queue.len());
        self.queue.insert(pos, event);
        Ok(())
    }

    /// Enqueues a scripted sequence of timestamped events.
    pub fn schedule_script<I>(&mut self, events: I) -> Result<(), MidiError>
    where
        I: IntoIterator<Item = MidiEvent>,
    {
        for event in events {
            self.push_event(event)?;
        }
        Ok(())
    }

    #[must_use]
    pub fn pending_len(&self) -> usize {
        self.queue.len()
    }
}

impl<C: Clock> MidiBackend for LoopbackBackend<C> {
    fn list_input_ports(&self) -> Result<Vec<MidiPortInfo>, MidiError> {
        Ok(self.ports.clone())
    }

    fn open_input(&mut self, port_id: &str) -> Result<(), MidiError> {
        if self.connected_port.is_some() {
            return Err(MidiError::AlreadyConnected);
        }
        if !self.ports.iter().any(|p| p.id == port_id) {
            return Err(MidiError::PortNotFound(port_id.to_string()));
        }
        self.connected_port = Some(port_id.to_string());
        Ok(())
    }

    fn close_input(&mut self) -> Result<(), MidiError> {
        if self.connected_port.is_none() {
            return Err(MidiError::NotConnected);
        }
        self.connected_port = None;
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.connected_port.is_some()
    }

    fn poll_event(&mut self) -> Result<Option<MidiEvent>, MidiError> {
        if self.connected_port.is_none() {
            return Err(MidiError::NotConnected);
        }
        let now = self.clock.now_us();
        if self
            .queue
            .front()
            .is_some_and(|next| next.timestamp_us <= now)
        {
            Ok(self.queue.pop_front())
        } else {
            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use rp_core::{Channel, FakeClock, MidiMessage, Note, TimestampUs, Velocity};

    use super::*;

    fn note_on(note: u8, vel: u8) -> MidiMessage {
        MidiMessage::NoteOn {
            channel: Channel::new(0).unwrap(),
            note: Note::new(note).unwrap(),
            velocity: Velocity::new(vel).unwrap(),
        }
    }

    #[test]
    fn enforces_connection_lifecycle_and_port_lookup() {
        let clock = FakeClock::new(0);
        let mut backend = LoopbackBackend::new(clock);

        assert!(!backend.is_connected());
        assert_eq!(backend.poll_event(), Err(MidiError::NotConnected));
        assert_eq!(backend.close_input(), Err(MidiError::NotConnected));
        assert_eq!(
            backend.open_input("unknown"),
            Err(MidiError::PortNotFound("unknown".to_string()))
        );

        let ports = backend.list_input_ports().unwrap();
        assert_eq!(ports.len(), 1);
        assert_eq!(ports[0].id, DEFAULT_LOOPBACK_PORT_ID);

        backend.open_input(DEFAULT_LOOPBACK_PORT_ID).unwrap();
        assert!(backend.is_connected());
        assert_eq!(
            backend.open_input(DEFAULT_LOOPBACK_PORT_ID),
            Err(MidiError::AlreadyConnected)
        );

        backend.close_input().unwrap();
        assert!(!backend.is_connected());
    }

    #[test]
    fn releases_scripted_events_deterministically_by_clock() {
        let clock = Arc::new(FakeClock::new(0));
        let mut backend = LoopbackBackend::new(Arc::clone(&clock));
        backend.open_input(DEFAULT_LOOPBACK_PORT_ID).unwrap();

        let e_late = MidiEvent::new(TimestampUs::from_micros(20_000), note_on(64, 90));
        let e_early = MidiEvent::new(TimestampUs::from_micros(10_000), note_on(60, 100));
        backend.schedule_script([e_late, e_early]).unwrap();

        assert_eq!(backend.poll_event().unwrap(), None);

        clock.advance_us(10_000);
        assert_eq!(backend.poll_event().unwrap(), Some(e_early));
        assert_eq!(backend.poll_event().unwrap(), None);

        clock.advance_us(10_000);
        assert_eq!(backend.poll_event().unwrap(), Some(e_late));
        assert_eq!(backend.pending_len(), 0);
    }

    #[test]
    fn enforces_bounded_queue_capacity() {
        let clock = FakeClock::new(0);
        let mut backend = LoopbackBackend::with_capacity(clock, 2);
        backend.push_message(note_on(60, 80)).unwrap();
        backend.push_message(note_on(64, 80)).unwrap();
        assert_eq!(
            backend.push_message(note_on(67, 80)),
            Err(MidiError::QueueFull { capacity: 2 })
        );
    }
}
