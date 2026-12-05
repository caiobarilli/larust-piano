use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError};

use rp_core::{Clock, MidiEvent, MidiMessage};

use crate::MidiError;

/// Counters observed at the software inbound queue boundary.
///
/// Note: `dropped_events == 0` proves no software queue overflow occurred,
/// not that the OS driver or USB hardware dropped zero packets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MidiStats {
    pub received_events: u64,
    pub dropped_events: u64,
    pub ignored_messages: u64,
}

#[derive(Debug, Default)]
struct AtomicCounters {
    received_events: AtomicU64,
    dropped_events: AtomicU64,
    ignored_messages: AtomicU64,
}

impl AtomicCounters {
    fn snapshot(&self) -> MidiStats {
        MidiStats {
            received_events: self.received_events.load(Ordering::Relaxed),
            dropped_events: self.dropped_events.load(Ordering::Relaxed),
            ignored_messages: self.ignored_messages.load(Ordering::Relaxed),
        }
    }
}

/// Non-blocking producer side used by OS MIDI callbacks.
#[derive(Debug)]
pub struct InboundProducer<C: Clock> {
    clock: C,
    sender: SyncSender<MidiEvent>,
    counters: Arc<AtomicCounters>,
}

impl<C: Clock> InboundProducer<C> {
    /// Decodes raw MIDI 1.0 bytes, stamps with `clock.now_us()`, and pushes
    /// without blocking. Unsupported/malformed bytes are counted as ignored;
    /// queue overflow is counted as dropped.
    pub fn ingest_raw_bytes(&self, bytes: &[u8]) {
        let timestamp_us = self.clock.now_us();
        let Ok(message) = MidiMessage::from_bytes(bytes) else {
            self.counters
                .ignored_messages
                .fetch_add(1, Ordering::Relaxed);
            return;
        };

        let event = MidiEvent::new(timestamp_us, message);
        match self.sender.try_send(event) {
            Ok(()) => {
                self.counters
                    .received_events
                    .fetch_add(1, Ordering::Relaxed);
            }
            Err(TrySendError::Full(_)) => {
                self.counters.dropped_events.fetch_add(1, Ordering::Relaxed);
            }
            Err(TrySendError::Disconnected(_)) => {}
        }
    }

    #[must_use]
    pub fn stats(&self) -> MidiStats {
        self.counters.snapshot()
    }
}

/// Consumer side polled by the engine thread.
#[derive(Debug)]
pub struct InboundConsumer {
    receiver: Receiver<MidiEvent>,
    counters: Arc<AtomicCounters>,
    disconnected: bool,
}

impl InboundConsumer {
    pub fn poll_event(&mut self) -> Result<Option<MidiEvent>, MidiError> {
        match self.receiver.try_recv() {
            Ok(event) => Ok(Some(event)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => {
                self.disconnected = true;
                Err(MidiError::NotConnected)
            }
        }
    }

    #[must_use]
    pub fn is_disconnected(&self) -> bool {
        self.disconnected
    }

    #[must_use]
    pub fn stats(&self) -> MidiStats {
        self.counters.snapshot()
    }
}

/// Creates a bounded, non-blocking inbound MIDI queue shared between callback and engine.
#[must_use]
pub fn bounded_channel<C: Clock>(
    clock: C,
    capacity: usize,
) -> (InboundProducer<C>, InboundConsumer) {
    let (sender, receiver) = mpsc::sync_channel(capacity.max(1));
    let counters = Arc::new(AtomicCounters::default());
    (
        InboundProducer {
            clock,
            sender,
            counters: Arc::clone(&counters),
        },
        InboundConsumer {
            receiver,
            counters,
            disconnected: false,
        },
    )
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use rp_core::{Channel, FakeClock, MidiMessage, Note, TimestampUs, Velocity};

    use super::*;

    #[test]
    fn preserves_fifo_order_and_monotonic_timestamps() {
        let clock = Arc::new(FakeClock::new(100));
        let (producer, mut consumer) = bounded_channel(Arc::clone(&clock), 8);

        producer.ingest_raw_bytes(&[0x90, 60, 100]);
        clock.advance_us(500);
        producer.ingest_raw_bytes(&[0x90, 64, 90]);
        clock.advance_us(500);
        producer.ingest_raw_bytes(&[0x80, 60, 0]);

        let e1 = consumer.poll_event().unwrap().unwrap();
        let e2 = consumer.poll_event().unwrap().unwrap();
        let e3 = consumer.poll_event().unwrap().unwrap();
        assert_eq!(consumer.poll_event().unwrap(), None);

        assert_eq!(e1.timestamp_us, TimestampUs::from_micros(100));
        assert_eq!(e2.timestamp_us, TimestampUs::from_micros(600));
        assert_eq!(e3.timestamp_us, TimestampUs::from_micros(1_100));
        assert_eq!(
            e1.message,
            MidiMessage::NoteOn {
                channel: Channel::new(0).unwrap(),
                note: Note::new(60).unwrap(),
                velocity: Velocity::new(100).unwrap(),
            }
        );
        assert_eq!(
            consumer.stats(),
            MidiStats {
                received_events: 3,
                dropped_events: 0,
                ignored_messages: 0,
            }
        );
    }

    #[test]
    fn counts_drops_on_queue_saturation_without_blocking() {
        let clock = FakeClock::new(0);
        let (producer, mut consumer) = bounded_channel(clock, 2);

        producer.ingest_raw_bytes(&[0x90, 60, 100]);
        producer.ingest_raw_bytes(&[0x90, 64, 100]);
        producer.ingest_raw_bytes(&[0x90, 67, 100]);
        producer.ingest_raw_bytes(&[0x90, 72, 100]);

        assert_eq!(
            consumer.stats(),
            MidiStats {
                received_events: 2,
                dropped_events: 2,
                ignored_messages: 0,
            }
        );

        let first = consumer.poll_event().unwrap().unwrap();
        let second = consumer.poll_event().unwrap().unwrap();
        assert_eq!(consumer.poll_event().unwrap(), None);
        assert_eq!(first.message.to_bytes(), [0x90, 60, 100]);
        assert_eq!(second.message.to_bytes(), [0x90, 64, 100]);
    }

    #[test]
    fn counts_invalid_and_unsupported_messages_without_failing() {
        let clock = FakeClock::new(0);
        let (producer, mut consumer) = bounded_channel(clock, 4);

        producer.ingest_raw_bytes(&[0xFE]); // Active Sensing (1 byte)
        producer.ingest_raw_bytes(&[0xF8]); // Timing Clock (1 byte)
        producer.ingest_raw_bytes(&[0xC0, 1, 0]); // Program Change (unsupported in M0)
        producer.ingest_raw_bytes(&[0x90, 200, 100]); // Out-of-range note
        producer.ingest_raw_bytes(&[0x90, 60, 80]); // Valid NoteOn

        let event = consumer.poll_event().unwrap().unwrap();
        assert_eq!(event.message.to_bytes(), [0x90, 60, 80]);
        assert_eq!(
            consumer.stats(),
            MidiStats {
                received_events: 1,
                dropped_events: 0,
                ignored_messages: 4,
            }
        );
    }

    #[test]
    fn reports_not_connected_after_producer_disconnects() {
        let clock = FakeClock::new(0);
        let (producer, mut consumer) = bounded_channel(clock, 4);

        producer.ingest_raw_bytes(&[0x90, 60, 100]);
        drop(producer);

        assert!(consumer.poll_event().unwrap().is_some());
        assert_eq!(consumer.poll_event(), Err(MidiError::NotConnected));
        assert!(consumer.is_disconnected());
    }
}
