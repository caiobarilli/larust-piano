//! Pure keyboard geometry and note naming (M1/R03).
//!
//! GUI-agnostic: rects are computed in abstract coordinate space so any renderer
//! (egui, headless tests) can consume them. No unsafe, no dependencies beyond `rp-core`.

/// Lowest note of the full 88-key range (A0).
pub const LOW_A0: u8 = 21;
/// Highest note of the full 88-key range (C8).
pub const HIGH_C8: u8 = 108;

const PITCH_CLASS_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// Width of a black key as a fraction of the white-key width.
const BLACK_WIDTH_FRACTION: f64 = 0.6;
/// Horizontal start of a black key as a fraction of the white-key width of the
/// white key one semitone below it.
const BLACK_OFFSET_FRACTION: f64 = 0.55;
/// Vertical extent of a black key as a fraction of the keyboard height.
const BLACK_HEIGHT_FRACTION: f64 = 0.62;

/// Returns `true` when `note` is a black (sharp) key.
#[must_use]
pub fn is_black(note: u8) -> bool {
    matches!(note % 12, 1 | 3 | 6 | 8 | 10)
}

/// Scientific pitch notation (English, `DEC-05`: labels `None`/`English`).
#[must_use]
pub fn note_name_english(note: u8) -> String {
    format!(
        "{}{}",
        PITCH_CLASS_NAMES[(note % 12) as usize],
        (note / 12).saturating_sub(1)
    )
}

/// Axis-aligned rectangle in abstract coordinates (origin top-left).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl KeyRect {
    #[must_use]
    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && x <= self.x + self.w && y >= self.y && y <= self.y + self.h
    }
}

/// Result of a pointer hit-test on [`KeyboardLayout`] (`ADR 0012` Décision 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyHit {
    pub note: u8,
    /// MIDI velocity (`1..=127`) derived from vertical Y inside the key
    /// (top = soft `1`, bottom = loud `127`).
    pub velocity: u8,
}

/// Keyboard geometry for an inclusive MIDI note range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyboardLayout {
    low: u8,
    high: u8,
    whites: u8,
}

impl KeyboardLayout {
    /// Builds a layout; `low` and `high` must be white keys so range edges align
    /// on the keyboard grid.
    ///
    /// # Errors
    /// Returns an error when the range is empty or its edges are black keys.
    pub fn new(low: u8, high: u8) -> Result<Self, String> {
        if low > high {
            return Err("empty note range".to_string());
        }
        if is_black(low) || is_black(high) {
            return Err("range edges must be white keys".to_string());
        }
        Ok(Self {
            whites: Self::count_whites(low, high),
            low,
            high,
        })
    }

    /// The full 88-key piano range (A0..=C8).
    #[must_use]
    pub const fn full_88() -> Self {
        Self {
            low: LOW_A0,
            high: HIGH_C8,
            whites: 52,
        }
    }

    #[must_use]
    pub fn low(&self) -> u8 {
        self.low
    }

    #[must_use]
    pub fn high(&self) -> u8 {
        self.high
    }

    #[must_use]
    pub const fn white_count(&self) -> usize {
        self.whites as usize
    }

    /// Number of white keys in an inclusive range (O(range), octave-invariant).
    #[must_use]
    pub fn count_whites(low: u8, high: u8) -> u8 {
        let (lo, hi) = if low <= high { (low, high) } else { return 0 };
        (lo..=hi).filter(|n| !is_black(*n)).count() as u8
    }

    /// Zero-based horizontal index of a white key inside the layout.
    #[must_use]
    pub fn white_index(&self, note: u8) -> Option<usize> {
        if note < self.low || note > self.high || is_black(note) {
            return None;
        }
        Some(Self::count_whites(self.low, note) as usize - 1)
    }

    /// Geometry of one key in a keyboard of the given total width and height.
    #[must_use]
    pub fn key_rect(&self, note: u8, width: f64, height: f64) -> Option<KeyRect> {
        if width <= 0.0 || height <= 0.0 {
            return None;
        }
        if is_black(note) {
            let prev_white = note.checked_sub(1)?;
            let xw = self.white_index(prev_white)? as f64;
            let w = width / self.white_count() as f64;
            return Some(KeyRect {
                x: xw * w + BLACK_OFFSET_FRACTION * w,
                y: 0.0,
                w: BLACK_WIDTH_FRACTION * w,
                h: BLACK_HEIGHT_FRACTION * height,
            });
        }
        let xw = self.white_index(note)? as f64;
        let w = width / self.white_count() as f64;
        Some(KeyRect {
            x: xw * w,
            y: 0.0,
            w,
            h: height,
        })
    }

    /// Pure pointer hit-test in keyboard-local coordinates `(0..=width, 0..=height)`
    /// (`ADR 0012` Décision 4):
    /// - Black keys are tested before white keys so overlapping regions resolve
    ///   to the raised black key.
    /// - Velocity (`1..=127`) is derived from vertical Y within the hit key:
    ///   top of the key = soft (`1`), bottom of the key = loud (`127`).
    #[must_use]
    pub fn hit_test(&self, x: f64, y: f64, width: f64, height: f64) -> Option<KeyHit> {
        if width <= 0.0 || height <= 0.0 || x < 0.0 || y < 0.0 || x > width || y > height {
            return None;
        }
        // Black keys first (drawn on top).
        for note in self.low..=self.high {
            if !is_black(note) {
                continue;
            }
            if let Some(rect) = self.key_rect(note, width, height)
                && rect.contains(x, y)
            {
                return Some(KeyHit {
                    note,
                    velocity: velocity_from_y(y, rect),
                });
            }
        }
        // White keys second.
        for note in self.low..=self.high {
            if is_black(note) {
                continue;
            }
            if let Some(rect) = self.key_rect(note, width, height)
                && rect.contains(x, y)
            {
                return Some(KeyHit {
                    note,
                    velocity: velocity_from_y(y, rect),
                });
            }
        }
        None
    }
}

fn velocity_from_y(y: f64, rect: KeyRect) -> u8 {
    if rect.h <= 0.0 {
        return 64;
    }
    let t = ((y - rect.y) / rect.h).clamp(0.0, 1.0);
    (1.0 + t * 126.0).round().clamp(1.0, 127.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_ranges_white_counts() {
        // 88 / 61 / 49 / 25 key controllers.
        assert_eq!(KeyboardLayout::new(21, 108).unwrap().white_count(), 52);
        assert_eq!(KeyboardLayout::new(36, 96).unwrap().white_count(), 36);
        assert_eq!(KeyboardLayout::new(36, 84).unwrap().white_count(), 29);
        assert_eq!(KeyboardLayout::new(48, 72).unwrap().white_count(), 15);
    }

    #[test]
    fn range_edges_must_be_white() {
        assert!(KeyboardLayout::new(22, 108).is_err());
        assert!(KeyboardLayout::new(21, 97).is_err());
    }

    #[test]
    fn black_keys_drawn_on_top_span_one_white_slot() {
        let layout = KeyboardLayout::full_88();
        let w = layout.white_count() as f64;
        let rect = layout.key_rect(22, w, 100.0).unwrap();
        assert!(rect.h < 100.0);
        // C#0 lies over the C0..D0 boundary region: inside its octave, right of C start.
        assert!(rect.x > 0.0 && rect.x + rect.w < 2.0);
    }

    #[test]
    fn white_keys_tile_the_keyboard_exactly() {
        let layout = KeyboardLayout::new(48, 72).unwrap();
        let total = 700.0;
        let w = total / layout.white_count() as f64;
        for note in 48..=72 {
            if is_black(note) {
                continue;
            }
            let r = layout.key_rect(note, total, 100.0).unwrap();
            assert_eq!(r.w, w);
            assert_eq!(r.h, 100.0);
        }
        // Last white key ends exactly at the total width.
        let last = layout.key_rect(72, total, 100.0).unwrap();
        assert!((last.x + last.w - total).abs() < 1e-9);
    }

    #[test]
    fn english_labels_match_scientific_pitch() {
        assert_eq!(note_name_english(21), "A0");
        assert_eq!(note_name_english(60), "C4");
        assert_eq!(note_name_english(108), "C8");
        assert_eq!(note_name_english(61), "C#4");
    }

    #[test]
    fn highlight_policy_tracks_note_ons_and_offs() {
        let mut active = ActiveNotes::default();
        assert!(!active.is_active(60));
        active.press(60);
        assert!(active.is_active(60));
        active.release(60);
        assert!(!active.is_active(60));
    }

    #[test]
    fn hit_test_prioritizes_black_keys_and_maps_vertical_y_to_velocity() {
        let layout = KeyboardLayout::full_88();
        let width = 1040.0; // 20 px per white key
        let height = 200.0;

        // C#4 (MIDI 61) overlaps C4 (60) and D4 (62) in the upper 62%.
        let cs4 = layout.key_rect(61, width, height).unwrap();
        let hit_top = layout
            .hit_test(cs4.x + cs4.w * 0.5, cs4.y + 1.0, width, height)
            .expect("black key top hit");
        let hit_mid = layout
            .hit_test(cs4.x + cs4.w * 0.5, cs4.y + cs4.h * 0.5, width, height)
            .expect("black key mid hit");
        let hit_bot = layout
            .hit_test(cs4.x + cs4.w * 0.5, cs4.y + cs4.h - 0.5, width, height)
            .expect("black key bottom hit");

        assert_eq!(hit_top.note, 61);
        assert_eq!(hit_mid.note, 61);
        assert_eq!(hit_bot.note, 61);
        assert!(hit_top.velocity < hit_mid.velocity);
        assert!(hit_mid.velocity < hit_bot.velocity);
        assert!(hit_top.velocity <= 4);
        assert!(hit_bot.velocity >= 124);

        // Below the black key, same X resolves to the white key underneath.
        let hit_below = layout
            .hit_test(cs4.x + 1.0, cs4.h + 20.0, width, height)
            .expect("white key below black key");
        assert!(!is_black(hit_below.note));

        // White key C4 top vs bottom velocity.
        let c4 = layout.key_rect(60, width, height).unwrap();
        let w_top = layout.hit_test(c4.x + 2.0, 0.0, width, height).unwrap();
        let w_bot = layout.hit_test(c4.x + 2.0, height, width, height).unwrap();
        assert_eq!(w_top.note, 60);
        assert_eq!(w_top.velocity, 1);
        assert_eq!(w_bot.note, 60);
        assert_eq!(w_bot.velocity, 127);

        // Out-of-bounds returns None.
        assert_eq!(layout.hit_test(-1.0, 50.0, width, height), None);
        assert_eq!(layout.hit_test(50.0, height + 1.0, width, height), None);
    }
}

/// Currently sounding notes for visual feedback (M1/R04).
#[derive(Debug, Clone)]
pub struct ActiveNotes([bool; 128]);

impl Default for ActiveNotes {
    fn default() -> Self {
        Self([false; 128])
    }
}

impl ActiveNotes {
    #[must_use]
    pub fn is_active(&self, note: u8) -> bool {
        self.0[note as usize]
    }

    /// Marks a note as sounding.
    pub fn press(&mut self, note: u8) {
        self.0[note as usize] = true;
    }

    /// Marks a note as released.
    pub fn release(&mut self, note: u8) {
        self.0[note as usize] = false;
    }
}
