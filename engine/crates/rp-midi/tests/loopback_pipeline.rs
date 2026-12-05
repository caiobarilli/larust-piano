use std::sync::Arc;

use rp_core::{
    Channel, ControlValue, FakeClock, MidiEvent, MidiMessage, Note, Pedal, PianoState, TimestampUs,
    Velocity,
};
use rp_midi::loopback::DEFAULT_LOOPBACK_PORT_ID;
use rp_midi::{LoopbackBackend, MidiBackend};

fn note_on(note: u8, vel: u8) -> MidiMessage {
    MidiMessage::NoteOn {
        channel: Channel::new(0).unwrap(),
        note: Note::new(note).unwrap(),
        velocity: Velocity::new(vel).unwrap(),
    }
}

fn note_off(note: u8) -> MidiMessage {
    MidiMessage::NoteOff {
        channel: Channel::new(0).unwrap(),
        note: Note::new(note).unwrap(),
        velocity: Velocity::new(0).unwrap(),
    }
}

fn sustain(value: u8) -> MidiMessage {
    MidiMessage::ControlChange {
        channel: Channel::new(0).unwrap(),
        controller: Pedal::CC_SUSTAIN,
        value: ControlValue::new(value).unwrap(),
    }
}

#[test]
fn loopback_drives_piano_state_deterministically_with_sustain_and_chord() {
    let clock = Arc::new(FakeClock::new(0));
    let mut midi = LoopbackBackend::new(Arc::clone(&clock));
    let mut piano = PianoState::new();

    midi.open_input(DEFAULT_LOOPBACK_PORT_ID).unwrap();
    midi.schedule_script([
        MidiEvent::new(TimestampUs::from_micros(0), sustain(127)),
        MidiEvent::new(TimestampUs::from_micros(1_000), note_on(60, 100)),
        MidiEvent::new(TimestampUs::from_micros(2_000), note_on(64, 95)),
        MidiEvent::new(TimestampUs::from_micros(3_000), note_on(67, 90)),
        MidiEvent::new(TimestampUs::from_micros(4_000), note_off(60)),
        MidiEvent::new(TimestampUs::from_micros(10_000), sustain(0)),
    ])
    .unwrap();

    clock.set_us(4_000);
    for event in midi.drain_events().unwrap() {
        piano.apply_event(event);
    }

    assert!(piano.pedals().sustain);
    assert!(!piano.is_physically_held(Note::new(60).unwrap()));
    assert!(piano.is_sounding(Note::new(60).unwrap()));
    assert_eq!(
        piano.active_chord().unwrap().notes(),
        &[
            Note::new(60).unwrap(),
            Note::new(64).unwrap(),
            Note::new(67).unwrap()
        ]
    );

    clock.set_us(10_000);
    for event in midi.drain_events().unwrap() {
        piano.apply_event(event);
    }

    assert!(!piano.pedals().sustain);
    assert!(!piano.is_sounding(Note::new(60).unwrap()));
    assert_eq!(
        piano.active_chord().unwrap().notes(),
        &[Note::new(64).unwrap(), Note::new(67).unwrap()]
    );
}
