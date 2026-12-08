use crate::midi::{Channel, MidiEvent, MidiMessage, Note, Pedal, PitchBend, Program, Velocity};

const MIDI_CHANNEL_COUNT: usize = 16;
const MIDI_NOTE_COUNT: usize = 128;

/// Binary switch view of the three standard piano pedals (`>= 64` pressed).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PedalState {
    pub sustain: bool,
    pub sostenuto: bool,
    pub soft: bool,
}

/// Raw 7-bit (`0..=127`) continuous values of the three standard piano pedals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PedalValues {
    pub sustain: u8,
    pub sostenuto: u8,
    pub soft: u8,
}

impl PedalValues {
    #[must_use]
    pub const fn as_switch_state(self) -> PedalState {
        PedalState {
            sustain: self.sustain >= 64,
            sostenuto: self.sostenuto >= 64,
            soft: self.soft >= 64,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PedalPosition {
    Pressed,
    Released,
}

impl PedalPosition {
    const fn from_cc_value(value: u8) -> Self {
        if value >= 64 {
            Self::Pressed
        } else {
            Self::Released
        }
    }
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

#[derive(Debug, Clone, PartialEq, Eq)]
struct ChannelState {
    physically_held: [bool; MIDI_NOTE_COUNT],
    sustain_held: [bool; MIDI_NOTE_COUNT],
    sostenuto_held: [bool; MIDI_NOTE_COUNT],
    velocities: [u8; MIDI_NOTE_COUNT],
    pedals: PedalValues,
    program: Program,
    pitch_bend: PitchBend,
}

impl ChannelState {
    const fn new() -> Self {
        Self {
            physically_held: [false; MIDI_NOTE_COUNT],
            sustain_held: [false; MIDI_NOTE_COUNT],
            sostenuto_held: [false; MIDI_NOTE_COUNT],
            velocities: [0; MIDI_NOTE_COUNT],
            pedals: PedalValues {
                sustain: 0,
                sostenuto: 0,
                soft: 0,
            },
            program: Program::ACOUSTIC_GRAND_PIANO,
            pitch_bend: PitchBend::CENTER,
        }
    }

    const fn is_sounding_idx(&self, idx: usize) -> bool {
        self.physically_held[idx] || self.sustain_held[idx] || self.sostenuto_held[idx]
    }

    fn set_sustain(&mut self, value: u8, position: PedalPosition) {
        self.pedals.sustain = value;
        if position == PedalPosition::Released {
            for idx in 0..MIDI_NOTE_COUNT {
                self.sustain_held[idx] = false;
                if !self.is_sounding_idx(idx) {
                    self.velocities[idx] = 0;
                }
            }
        }
    }

    fn set_sostenuto(&mut self, value: u8, position: PedalPosition) {
        let was_pressed = self.pedals.sostenuto >= 64;
        match position {
            PedalPosition::Pressed if !was_pressed => {
                // Sostenuto captures only notes physically held at the moment it is pressed.
                self.sostenuto_held = self.physically_held;
            }
            PedalPosition::Released => {
                for idx in 0..MIDI_NOTE_COUNT {
                    self.sostenuto_held[idx] = false;
                    if !self.is_sounding_idx(idx) {
                        self.velocities[idx] = 0;
                    }
                }
            }
            PedalPosition::Pressed => {}
        }
        self.pedals.sostenuto = value;
    }

    fn release_all_notes(&mut self) {
        self.physically_held = [false; MIDI_NOTE_COUNT];
        self.sustain_held = [false; MIDI_NOTE_COUNT];
        self.sostenuto_held = [false; MIDI_NOTE_COUNT];
        self.velocities = [0; MIDI_NOTE_COUNT];
    }

    fn reset_controllers(&mut self) {
        self.set_sustain(0, PedalPosition::Released);
        self.set_sostenuto(0, PedalPosition::Released);
        self.pedals.soft = 0;
        self.pitch_bend = PitchBend::CENTER;
    }

    fn reset(&mut self) {
        self.release_all_notes();
        self.pedals = PedalValues::default();
        self.program = Program::ACOUSTIC_GRAND_PIANO;
        self.pitch_bend = PitchBend::CENTER;
    }
}

/// Deterministic 16-channel state machine for piano keys, chords, pedals,
/// General MIDI programs, and pitch bend (`ADR 0003`, `ADR 0011`).
///
/// Built above `MidiEvent` so chords are derived from active sounding state
/// rather than temporal event coalescing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PianoState {
    channels: [ChannelState; MIDI_CHANNEL_COUNT],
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
            channels: [const { ChannelState::new() }; MIDI_CHANNEL_COUNT],
        }
    }

    /// Applies a timestamped `MidiEvent` to the state machine.
    pub fn apply_event(&mut self, event: MidiEvent) {
        self.apply_message(event.message);
    }

    /// Applies a `MidiMessage` to its addressed channel.
    pub fn apply_message(&mut self, message: MidiMessage) {
        match message.normalize() {
            MidiMessage::NoteOn {
                channel,
                note,
                velocity,
            } => {
                let ch = &mut self.channels[channel.as_usize()];
                let idx = note.as_usize();
                ch.physically_held[idx] = true;
                ch.sustain_held[idx] = false;
                ch.velocities[idx] = velocity.as_u8();
            }
            MidiMessage::NoteOff { channel, note, .. } => {
                let ch = &mut self.channels[channel.as_usize()];
                let idx = note.as_usize();
                ch.physically_held[idx] = false;
                if ch.pedals.sustain >= 64 && ch.velocities[idx] > 0 {
                    ch.sustain_held[idx] = true;
                }
                if !ch.is_sounding_idx(idx) {
                    ch.velocities[idx] = 0;
                }
            }
            MidiMessage::ControlChange {
                channel,
                controller,
                value,
            } => {
                let ch = &mut self.channels[channel.as_usize()];
                let raw = value.as_u8();
                let pos = PedalPosition::from_cc_value(raw);
                match controller {
                    Pedal::CC_SUSTAIN => ch.set_sustain(raw, pos),
                    Pedal::CC_SOSTENUTO => ch.set_sostenuto(raw, pos),
                    Pedal::CC_SOFT => ch.pedals.soft = raw,
                    Pedal::CC_ALL_SOUND_OFF | Pedal::CC_ALL_NOTES_OFF => ch.release_all_notes(),
                    Pedal::CC_RESET_ALL_CONTROLLERS => ch.reset_controllers(),
                    _ => {}
                }
            }
            MidiMessage::ProgramChange { channel, program } => {
                self.channels[channel.as_usize()].program = program;
            }
            MidiMessage::PitchBend { channel, value } => {
                self.channels[channel.as_usize()].pitch_bend = value;
            }
        }
    }

    /// Resets all 16 channels (keys, pedals, programs, pitch bend) to idle.
    pub fn reset(&mut self) {
        for ch in &mut self.channels {
            ch.reset();
        }
    }

    #[must_use]
    pub const fn is_physically_held_on(&self, channel: Channel, note: Note) -> bool {
        self.channels[channel.as_usize()].physically_held[note.as_usize()]
    }

    #[must_use]
    pub const fn is_sounding_on(&self, channel: Channel, note: Note) -> bool {
        self.channels[channel.as_usize()].is_sounding_idx(note.as_usize())
    }

    /// True if `note` is physically held on any MIDI channel.
    #[must_use]
    pub fn is_physically_held(&self, note: Note) -> bool {
        let idx = note.as_usize();
        self.channels.iter().any(|ch| ch.physically_held[idx])
    }

    /// True if `note` is sounding (physical, sustain, or sostenuto) on any MIDI channel.
    #[must_use]
    pub fn is_sounding(&self, note: Note) -> bool {
        let idx = note.as_usize();
        self.channels.iter().any(|ch| ch.is_sounding_idx(idx))
    }

    /// Highest active velocity of `note` across all currently sounding channels.
    #[must_use]
    pub fn note_velocity(&self, note: Note) -> Option<Velocity> {
        let idx = note.as_usize();
        let max_vel = self
            .channels
            .iter()
            .filter(|ch| ch.is_sounding_idx(idx))
            .map(|ch| ch.velocities[idx])
            .max()?;
        Velocity::new(max_vel).ok()
    }

    /// Aggregated switch pedal state across channels (true if pressed on any channel).
    #[must_use]
    pub fn pedals(&self) -> PedalState {
        PedalState {
            sustain: self.channels.iter().any(|ch| ch.pedals.sustain >= 64),
            sostenuto: self.channels.iter().any(|ch| ch.pedals.sostenuto >= 64),
            soft: self.channels.iter().any(|ch| ch.pedals.soft >= 64),
        }
    }

    /// Continuous 7-bit pedal values (`0..=127`) for `channel`.
    #[must_use]
    pub const fn channel_pedals(&self, channel: Channel) -> PedalValues {
        self.channels[channel.as_usize()].pedals
    }

    /// Active General MIDI program on `channel`.
    #[must_use]
    pub const fn channel_program(&self, channel: Channel) -> Program {
        self.channels[channel.as_usize()].program
    }

    /// Active 14-bit pitch bend on `channel`.
    #[must_use]
    pub const fn channel_pitch_bend(&self, channel: Channel) -> PitchBend {
        self.channels[channel.as_usize()].pitch_bend
    }

    #[must_use]
    pub fn sounding_notes(&self) -> Vec<Note> {
        let mut notes = Vec::new();
        for idx in 0..MIDI_NOTE_COUNT {
            if self.channels.iter().any(|ch| ch.is_sounding_idx(idx))
                && let Ok(note) = Note::new(idx as u8)
            {
                notes.push(note);
            }
        }
        notes
    }

    #[must_use]
    pub fn physically_held_notes(&self) -> Vec<Note> {
        let mut notes = Vec::new();
        for idx in 0..MIDI_NOTE_COUNT {
            if self.channels.iter().any(|ch| ch.physically_held[idx])
                && let Ok(note) = Note::new(idx as u8)
            {
                notes.push(note);
            }
        }
        notes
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

    #[test]
    fn isolates_channels_programs_pitch_bend_and_continuous_pedals() {
        let mut state = PianoState::new();
        let ch0 = Channel::new(0).unwrap();
        let ch9 = Channel::PERCUSSION;
        let c4 = Note::new(60).unwrap();

        state.apply_message(MidiMessage::ProgramChange {
            channel: ch0,
            program: Program::new(40).unwrap(),
        });
        state.apply_message(MidiMessage::PitchBend {
            channel: ch0,
            value: PitchBend::new(10_000).unwrap(),
        });
        state.apply_message(MidiMessage::ControlChange {
            channel: ch0,
            controller: Pedal::CC_SUSTAIN,
            value: ControlValue::new(72).unwrap(),
        });
        state.apply_message(MidiMessage::NoteOn {
            channel: ch9,
            note: c4,
            velocity: Velocity::new(110).unwrap(),
        });

        assert_eq!(state.channel_program(ch0), Program::new(40).unwrap());
        assert_eq!(state.channel_program(ch9), Program::ACOUSTIC_GRAND_PIANO);
        assert_eq!(
            state.channel_pitch_bend(ch0),
            PitchBend::new(10_000).unwrap()
        );
        assert_eq!(state.channel_pedals(ch0).sustain, 72);
        assert_eq!(state.channel_pedals(ch9).sustain, 0);
        assert!(state.is_sounding_on(ch9, c4));
        assert!(!state.is_sounding_on(ch0, c4));
        assert!(state.is_sounding(c4));
    }
}
