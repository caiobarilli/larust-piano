//! `rp-render` — keyboard geometry and visual state (M1/R03/R04).
//!
//! The library is pure and headless-testable; the `rp-freeplay` binary adds the
//! egui/eframe shell (DEC-01 spike) and real MIDI input via `rp-midi`.

pub mod keyboard;

pub use keyboard::{
    ActiveNotes, HIGH_C8, KeyHit, KeyRect, KeyboardLayout, LOW_A0, is_black, note_name_english,
};
