//! General MIDI Level 1 (GM1) 16 families and 128 program names (`REQ 2`, `ADR 0011`).

use crate::midi::Program;

/// The 16 standard General MIDI Level 1 instrument families (8 programs each).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GmFamily {
    Piano = 0,
    ChromaticPercussion = 1,
    Organ = 2,
    Guitar = 3,
    Bass = 4,
    Strings = 5,
    Ensemble = 6,
    Brass = 7,
    Reed = 8,
    Pipe = 9,
    SynthLead = 10,
    SynthPad = 11,
    SynthEffects = 12,
    Ethnic = 13,
    Percussive = 14,
    SoundEffects = 15,
}

impl GmFamily {
    pub const ALL: [Self; 16] = [
        Self::Piano,
        Self::ChromaticPercussion,
        Self::Organ,
        Self::Guitar,
        Self::Bass,
        Self::Strings,
        Self::Ensemble,
        Self::Brass,
        Self::Reed,
        Self::Pipe,
        Self::SynthLead,
        Self::SynthPad,
        Self::SynthEffects,
        Self::Ethnic,
        Self::Percussive,
        Self::SoundEffects,
    ];

    #[must_use]
    pub const fn from_program(program: Program) -> Self {
        Self::ALL[(program.as_u8() / 8) as usize]
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Piano => "Piano",
            Self::ChromaticPercussion => "Chromatic Percussion",
            Self::Organ => "Organ",
            Self::Guitar => "Guitar",
            Self::Bass => "Bass",
            Self::Strings => "Strings",
            Self::Ensemble => "Ensemble",
            Self::Brass => "Brass",
            Self::Reed => "Reed",
            Self::Pipe => "Pipe",
            Self::SynthLead => "Synth Lead",
            Self::SynthPad => "Synth Pad",
            Self::SynthEffects => "Synth Effects",
            Self::Ethnic => "Ethnic",
            Self::Percussive => "Percussive",
            Self::SoundEffects => "Sound Effects",
        }
    }
}

/// Canonical General MIDI Level 1 program names (`0..=127`).
pub const GM1_PROGRAM_NAMES: [&str; 128] = [
    // 0..8 Piano
    "Acoustic Grand Piano",
    "Bright Acoustic Piano",
    "Electric Grand Piano",
    "Honky-tonk Piano",
    "Electric Piano 1",
    "Electric Piano 2",
    "Harpsichord",
    "Clavi",
    // 8..16 Chromatic Percussion
    "Celesta",
    "Glockenspiel",
    "Music Box",
    "Vibraphone",
    "Marimba",
    "Xylophone",
    "Tubular Bells",
    "Dulcimer",
    // 16..24 Organ
    "Drawbar Organ",
    "Percussive Organ",
    "Rock Organ",
    "Church Organ",
    "Reed Organ",
    "Accordion",
    "Harmonica",
    "Tango Accordion",
    // 24..32 Guitar
    "Acoustic Guitar (nylon)",
    "Acoustic Guitar (steel)",
    "Electric Guitar (jazz)",
    "Electric Guitar (clean)",
    "Electric Guitar (muted)",
    "Overdriven Guitar",
    "Distortion Guitar",
    "Guitar Harmonics",
    // 32..40 Bass
    "Acoustic Bass",
    "Electric Bass (finger)",
    "Electric Bass (pick)",
    "Fretless Bass",
    "Slap Bass 1",
    "Slap Bass 2",
    "Synth Bass 1",
    "Synth Bass 2",
    // 40..48 Strings
    "Violin",
    "Viola",
    "Cello",
    "Contrabass",
    "Tremolo Strings",
    "Pizzicato Strings",
    "Orchestral Harp",
    "Timpani",
    // 48..56 Ensemble
    "String Ensemble 1",
    "String Ensemble 2",
    "SynthStrings 1",
    "SynthStrings 2",
    "Choir Aahs",
    "Voice Oohs",
    "Synth Voice",
    "Orchestra Hit",
    // 56..64 Brass
    "Trumpet",
    "Trombone",
    "Tuba",
    "Muted Trumpet",
    "French Horn",
    "Brass Section",
    "SynthBrass 1",
    "SynthBrass 2",
    // 64..72 Reed
    "Soprano Sax",
    "Alto Sax",
    "Tenor Sax",
    "Baritone Sax",
    "Oboe",
    "English Horn",
    "Bassoon",
    "Clarinet",
    // 72..80 Pipe
    "Piccolo",
    "Flute",
    "Recorder",
    "Pan Flute",
    "Blown Bottle",
    "Shakuhachi",
    "Whistle",
    "Ocarina",
    // 80..88 Synth Lead
    "Lead 1 (square)",
    "Lead 2 (sawtooth)",
    "Lead 3 (calliope)",
    "Lead 4 (chiff)",
    "Lead 5 (charang)",
    "Lead 6 (voice)",
    "Lead 7 (fifths)",
    "Lead 8 (bass + lead)",
    // 88..96 Synth Pad
    "Pad 1 (new age)",
    "Pad 2 (warm)",
    "Pad 3 (polysynth)",
    "Pad 4 (choir)",
    "Pad 5 (bowed)",
    "Pad 6 (metallic)",
    "Pad 7 (halo)",
    "Pad 8 (sweep)",
    // 96..104 Synth Effects
    "FX 1 (rain)",
    "FX 2 (soundtrack)",
    "FX 3 (crystal)",
    "FX 4 (atmosphere)",
    "FX 5 (brightness)",
    "FX 6 (goblins)",
    "FX 7 (echoes)",
    "FX 8 (sci-fi)",
    // 104..112 Ethnic
    "Sitar",
    "Banjo",
    "Shamisen",
    "Koto",
    "Kalimba",
    "Bag pipe",
    "Fiddle",
    "Shanai",
    // 112..120 Percussive
    "Tinkle Bell",
    "Agogo",
    "Steel Drums",
    "Woodblock",
    "Taiko Drum",
    "Melodic Tom",
    "Synth Drum",
    "Reverse Cymbal",
    // 120..128 Sound Effects
    "Guitar Fret Noise",
    "Breath Noise",
    "Seashore",
    "Bird Tweet",
    "Telephone Ring",
    "Helicopter",
    "Applause",
    "Gunshot",
];

/// Returns the canonical General MIDI Level 1 name for `program`.
#[must_use]
pub const fn program_name(program: Program) -> &'static str {
    GM1_PROGRAM_NAMES[program.as_u8() as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_all_128_programs_to_16_families() {
        assert_eq!(
            program_name(Program::ACOUSTIC_GRAND_PIANO),
            "Acoustic Grand Piano"
        );
        assert_eq!(
            GmFamily::from_program(Program::ACOUSTIC_GRAND_PIANO),
            GmFamily::Piano
        );
        assert_eq!(program_name(Program::new(127).expect("valid")), "Gunshot");
        assert_eq!(
            GmFamily::from_program(Program::new(127).expect("valid")),
            GmFamily::SoundEffects
        );
        for raw in 0..=127_u8 {
            let p = Program::new(raw).expect("valid GM program");
            assert!(!program_name(p).is_empty());
            assert!(!GmFamily::from_program(p).name().is_empty());
        }
    }
}
