use crate::midi::{MidiEvent, MidiMessage, Note, Pedal, Velocity};

const MIDI_NOTE_COUNT: usize = 128;

/// Current binary state of the three standard piano pedals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PedalState {
    pub sustain: bool,
    pub sostenuto: bool,
    pub soft: bool,
}

/// Snapshot of two or more simultaneously sounding notes derived from `PianoState`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveChord {
    notes: Vec<Note>,
}

impl ActiveChord {
    #[must_use]
    pub fn notes(&self) -> &[Note] {
        &self.notes
    }
}

/// Deterministic state machine for piano keys, chords, and pedals.
///
/// Built above `MidiEvent` so chords are derived from active sounding state
/// rather than temporal event coalescing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PianoState {
    physically_held: [bool; MIDI_NOTE_COUNT],
    sustain_held: [bool; MIDI_NOTE_COUNT],
    sostenuto_held: [bool; MIDI_NOTE_COUNT],
    velocities: [u8; MIDI_NOTE_COUNT],
    pedals: PedalState,
}

impl Default for PianoState {
    fn default() -> Self {
        Self::new()
    }
}

impl PianoState {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            physically_held: [false; MIDI_NOTE_COUNT],
            sustain_held: [false; MIDI_NOTE_COUNT],
            sostenuto_held: [false; MIDI_NOTE_COUNT],
            velocities: [0; MIDI_NOTE_COUNT],
            pedals: PedalState {
                sustain: false,
                sostenuto: false,
                soft: false,
            },
        }
    }

    /// Applies a timestamped `MidiEvent` to the state machine.
    pub fn apply_event(&mut self, event: MidiEvent) {
        self.apply_message(event.message);
    }

    /// Applies a `MidiMessage` to the state machine.
    pub fn apply_message(&mut self, message: MidiMessage) {
        match message.normalize() {
            MidiMessage::NoteOn { note, velocity, .. } => {
                let idx = note.as_usize();
                self.physically_held[idx] = true;
                self.sustain_held[idx] = false;
                self.velocities[idx] = velocity.as_u8();
            }
            MidiMessage::NoteOff { note, .. } => {
                let idx = note.as_usize();
                self.physically_held[idx] = false;
                if self.pedals.sustain && self.velocities[idx] > 0 {
                    self.sustain_held[idx] = true;
                }
                if !self.is_sounding_idx(idx) {
                    self.velocities[idx] = 0;
                }
            }
            MidiMessage::ControlChange {
                controller, value, ..
            } => match controller {
                Pedal::CC_SUSTAIN => self.set_sustain(value.is_pressed()),
                Pedal::CC_SOSTENUTO => self.set_sostenuto(value.is_pressed()),
                Pedal::CC_SOFT => self.pedals.soft = value.is_pressed(),
                Pedal::CC_ALL_SOUND_OFF | Pedal::CC_ALL_NOTES_OFF => self.release_all_notes(),
                _ => {}
            },
        }
    }

    fn set_sustain(&mut self, pressed: bool) {
        self.pedals.sustain = pressed;
        if !pressed {
            for idx in 0..MIDI_NOTE_COUNT {
                self.sustain_held[idx] = false;
                if !self.is_sounding_idx(idx) {
                    self.velocities[idx] = 0;
                }
            }
        }
    }

    fn set_sostenuto(&mut self, pressed: bool) {
        if pressed && !self.pedals.sostenuto {
            // Sostenuto captures only notes physically held at the moment it is pressed.
            self.sostenuto_held = self.physically_held;
        } else if !pressed {
            for idx in 0..MIDI_NOTE_COUNT {
                self.sostenuto_held[idx] = false;
                if !self.is_sounding_idx(idx) {
                    self.velocities[idx] = 0;
                }
            }
        }
        self.pedals.sostenuto = pressed;
    }

    fn release_all_notes(&mut self) {
        self.physically_held = [false; MIDI_NOTE_COUNT];
        self.sustain_held = [false; MIDI_NOTE_COUNT];
        self.sostenuto_held = [false; MIDI_NOTE_COUNT];
        self.velocities = [0; MIDI_NOTE_COUNT];
    }

    /// Resets all keys and pedals to idle.
    pub fn reset(&mut self) {
        self.release_all_notes();
        self.pedals = PedalState::default();
    }

    #[must_use]
    const fn is_sounding_idx(&self, idx: usize) -> bool {
        self.physically_held[idx] || self.sustain_held[idx] || self.sostenuto_held[idx]
    }

    #[must_use]
    pub const fn is_physically_held(&self, note: Note) -> bool {
        self.physically_held[note.as_usize()]
    }

    #[must_use]
    pub const fn is_sounding(&self, note: Note) -> bool {
        self.is_sounding_idx(note.as_usize())
    }

    #[must_use]
    pub fn note_velocity(&self, note: Note) -> Option<Velocity> {
        let idx = note.as_usize();
        if self.is_sounding_idx(idx) {
            Velocity::new(self.velocities[idx]).ok()
        } else {
            None
        }
    }

    #[must_use]
    pub const fn pedals(&self) -> PedalState {
        self.pedals
    }

    #[must_use]
    pub fn sounding_notes(&self) -> Vec<Note> {
        let mut notes = Vec::new();
        for idx in 0..MIDI_NOTE_COUNT {
            if self.is_sounding_idx(idx)
                && let Ok(note) = Note::new(idx as u8)
            {
                notes.push(note);
            }
        }
        notes
    }

    #[must_use]
    pub fn physically_held_notes(&self) -> Vec<Note> {
        self.physically_held
            .iter()
            .enumerate()
            .filter_map(|(idx, &held)| held.then(|| Note::new(idx as u8).ok()).flatten())
            .collect()
    }

    /// Returns the active chord whenever 2 or more notes are currently sounding.
    #[must_use]
    pub fn active_chord(&self) -> Option<ActiveChord> {
        let notes = self.sounding_notes();
        if notes.len() >= 2 {
            Some(ActiveChord { notes })
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::midi::{Channel, ControlValue};

    fn note_on(n: u8, v: u8) -> MidiMessage {
        MidiMessage::NoteOn {
            channel: Channel::new(0).unwrap(),
            note: Note::new(n).unwrap(),
            velocity: Velocity::new(v).unwrap(),
        }
    }

    fn note_off(n: u8) -> MidiMessage {
        MidiMessage::NoteOff {
            channel: Channel::new(0).unwrap(),
            note: Note::new(n).unwrap(),
            velocity: Velocity::new(0).unwrap(),
        }
    }

    fn cc(controller: u8, value: u8) -> MidiMessage {
        MidiMessage::ControlChange {
            channel: Channel::new(0).unwrap(),
            controller,
            value: ControlValue::new(value).unwrap(),
        }
    }

    #[test]
    fn tracks_single_note_and_zero_velocity_release() {
        let mut state = PianoState::new();
        let c4 = Note::new(60).unwrap();

        state.apply_message(note_on(60, 100));
        assert!(state.is_physically_held(c4));
        assert!(state.is_sounding(c4));
        assert_eq!(state.note_velocity(c4), Some(Velocity::new(100).unwrap()));
        assert!(state.active_chord().is_none());

        state.apply_message(note_on(60, 0));
        assert!(!state.is_physically_held(c4));
        assert!(!state.is_sounding(c4));
        assert_eq!(state.note_velocity(c4), None);
    }

    #[test]
    fn tracks_chord_from_active_sounding_notes() {
        let mut state = PianoState::new();
        for n in [64, 60, 67] {
            state.apply_message(note_on(n, 90));
        }

        let chord = state
            .active_chord()
            .expect("C major triad should be active");
        assert_eq!(
            chord.notes(),
            &[
                Note::new(60).unwrap(),
                Note::new(64).unwrap(),
                Note::new(67).unwrap()
            ]
        );

        state.apply_message(note_off(64));
        state.apply_message(note_off(67));
        assert!(state.active_chord().is_none());
        assert_eq!(state.sounding_notes(), vec![Note::new(60).unwrap()]);
    }

    #[test]
    fn sustain_pedal_holds_released_notes_until_pedal_up() {
        let mut state = PianoState::new();
        let c4 = Note::new(60).unwrap();
        let e4 = Note::new(64).unwrap();

        state.apply_message(cc(Pedal::CC_SUSTAIN, 127));
        assert!(state.pedals().sustain);

        state.apply_message(note_on(60, 80));
        state.apply_message(note_on(64, 85));
        state.apply_message(note_off(60));

        assert!(!state.is_physically_held(c4));
        assert!(state.is_sounding(c4));
        assert!(state.is_physically_held(e4));
        assert_eq!(state.active_chord().unwrap().notes(), &[c4, e4]);

        state.apply_message(cc(Pedal::CC_SUSTAIN, 0));
        assert!(!state.pedals().sustain);
        assert!(!state.is_sounding(c4));
        assert!(state.is_sounding(e4));
    }

    #[test]
    fn sostenuto_captures_only_notes_held_at_press_time() {
        let mut state = PianoState::new();
        let c3 = Note::new(48).unwrap();
        let c4 = Note::new(60).unwrap();

        state.apply_message(note_on(48, 90));
        state.apply_message(cc(Pedal::CC_SOSTENUTO, 127));
        assert!(state.pedals().sostenuto);

        state.apply_message(note_on(60, 90));
        state.apply_message(note_off(48));
        state.apply_message(note_off(60));

        assert!(state.is_sounding(c3));
        assert!(!state.is_sounding(c4));

        state.apply_message(cc(Pedal::CC_SOSTENUTO, 0));
        assert!(!state.pedals().sostenuto);
        assert!(!state.is_sounding(c3));
    }

    #[test]
    fn soft_pedal_and_all_notes_off_work() {
        let mut state = PianoState::new();
        state.apply_message(cc(Pedal::CC_SOFT, 64));
        assert!(state.pedals().soft);

        state.apply_message(cc(Pedal::CC_SUSTAIN, 127));
        state.apply_message(note_on(60, 100));
        state.apply_message(note_off(60));
        assert!(state.is_sounding(Note::new(60).unwrap()));

        state.apply_message(cc(Pedal::CC_ALL_NOTES_OFF, 0));
        assert!(state.sounding_notes().is_empty());

        state.reset();
        assert_eq!(state.pedals(), PedalState::default());
    }
}
