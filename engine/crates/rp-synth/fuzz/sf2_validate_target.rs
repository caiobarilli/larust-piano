//! `cargo-fuzz` / libFuzzer target for defensive `.sf2` pre-allocation
//! validation + `rustysynth::SoundFont::new` parsing (`ADR 0011` Q4 / R06.2).
//!
//! Run with `cargo-fuzz` (nightly):
//! ```text
//! cargo +nightly fuzz run sf2_validate_target
//! ```
//!
//! Security property asserted:
//! - `validate_sf2_reader` MUST never panic and MUST reject any oversized,
//!   truncated, odd-sized, non-UTF-8, or out-of-bounds input before
//!   `SoundFont::new` allocates waveform memory.
//! - Any input accepted by `validate_sf2_reader` MUST NOT panic inside
//!   `rustysynth::SoundFont::new`.

#![no_main]

use std::io::Cursor;

use libfuzzer_sys::fuzz_target;
use rp_synth::sf2::{MAX_SF2_BYTES, validate_sf2_reader};

fuzz_target!(|data: &[u8]| {
    let mut cursor = Cursor::new(data);
    if validate_sf2_reader(&mut cursor, data.len() as u64, MAX_SF2_BYTES).is_ok() {
        cursor.set_position(0);
        let _ = rustysynth::SoundFont::new(&mut cursor);
    }
});
