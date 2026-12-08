//! Concurrency integration test for the SPSC ring (ADR 0008, D-R05.7 test 1):
//! real producer/consumer threads, 1M events, FIFO of delivered events and a
//! consistent ledger (`pushed == popped + in_flight + dropped`).

use std::thread;

use rp_core::{Channel, MidiEvent, MidiMessage, Note, TimestampUs, Velocity};
use rp_midi::spsc;

const EVENTS: u64 = 1_000_000;

fn event(seq: u64) -> MidiEvent {
    MidiEvent {
        timestamp_us: TimestampUs::from_micros(seq),
        message: MidiMessage::NoteOn {
            channel: Channel::new(0).expect("valid"),
            note: Note::new(60).expect("valid"),
            velocity: Velocity::new(100).expect("valid"),
        },
    }
}

#[test]
fn concurrent_producer_consumer_keeps_fifo_and_ledger() {
    let (producer, consumer) = spsc::new(1024).expect("valid capacity");

    let producer_thread = thread::spawn(move || {
        for seq in 0..EVENTS {
            producer.push(event(seq)).ok(); // wait-free: drops are counted
        }
        // Drop here sets `closed` BEFORE the thread ends; returning the handle
        // would defer the Drop to `join()` and hang the consumer.
    });

    let mut received: Vec<u64> = Vec::new();
    let mut last: Option<u64> = None;
    // Terminates when the producer is gone AND the ring is fully drained;
    // legitimate drops (consumer slower than producer) are counted, not
    // treated as missing data.
    while !consumer.closed() || consumer.stats().queued() > 0 {
        consumer.drain(&mut |event| {
            let seq = event.timestamp_us.as_micros();
            assert!(
                last.is_none_or(|prev| seq > prev),
                "FIFO violated: {seq:?} after {last:?}"
            );
            last = Some(seq);
            received.push(seq);
        });
        if !consumer.closed() {
            std::hint::spin_loop();
        }
    }

    producer_thread.join().expect("producer thread panicked");
    let stats = consumer.stats();
    // Wait-free contract: every one of the 1M push attempts either entered the
    // ring (pushed) or was counted as dropped — none is hidden.
    assert_eq!(
        stats.pushed + stats.dropped,
        EVENTS,
        "every push attempt is accounted"
    );
    assert_eq!(stats.queued(), 0, "ring empty at the end");
    // Ledger: attempts = pushed + dropped; at the end the queue is empty, so
    // every accepted event was consumed (popped == pushed) and FIFO held.
    assert_eq!(
        stats.popped, stats.pushed,
        "queue empty: nothing left in flight"
    );
    assert!(stats.popped >= 1, "the consumer must have received events");
    // FIFO: every delivered sequence is strictly increasing (drops create
    // gaps in the stream, but never reorder or duplicate).
    for pair in received.windows(2) {
        assert!(pair[1] > pair[0], "FIFO violated: {pair:?}");
    }
    assert!(
        received.last().is_none_or(|last| *last < EVENTS),
        "delivered sequences must come from the pushed range"
    );
}
