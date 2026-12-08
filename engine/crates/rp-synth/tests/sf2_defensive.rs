//! Defensive `.sf2` validation, SHA-256 integrity (`sha2`), malformed input
//! rejection, deterministic fuzz/mutation corpus, manifest schema verification,
//! and opt-in real SoundFont benchmark (`ADR 0011` R06.2).

use std::io::Cursor;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;

use rp_synth::sf2::{
    MAX_SF2_BYTES, Sf2Error, sha256_file_bounded, sha256_hex_bytes, validate_sf2_file,
    validate_sf2_reader,
};

fn push_chunk(dst: &mut Vec<u8>, id: &[u8; 4], payload: &[u8]) {
    dst.extend_from_slice(id);
    dst.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    dst.extend_from_slice(payload);
    if !payload.len().is_multiple_of(2) {
        dst.push(0);
    }
}

fn push_list(dst: &mut Vec<u8>, list_type: &[u8; 4], body: &[u8]) {
    let mut payload = Vec::with_capacity(4 + body.len());
    payload.extend_from_slice(list_type);
    payload.extend_from_slice(body);
    push_chunk(dst, b"LIST", &payload);
}

fn fixed_str_20(s: &str) -> [u8; 20] {
    let mut buf = [0_u8; 20];
    let bytes = s.as_bytes();
    let n = bytes.len().min(19);
    buf[..n].copy_from_slice(&bytes[..n]);
    buf
}

fn build_minimal_valid_sf2() -> Vec<u8> {
    let mut info = Vec::new();
    push_chunk(&mut info, b"ifil", &[2, 0, 1, 0]);
    push_chunk(&mut info, b"isng", b"EMU8000\0");
    push_chunk(&mut info, b"INAM", b"TestBank\0\0");
    push_chunk(&mut info, b"ICOP", b"MIT\0");

    let sample_count = 256_usize;
    let guard_samples = 46_usize;
    let total_samples = sample_count + guard_samples;
    let mut smpl = Vec::with_capacity(total_samples * 2);
    for i in 0..sample_count {
        let s: i16 = if (i % 16) < 8 { 8000 } else { -8000 };
        smpl.extend_from_slice(&s.to_le_bytes());
    }
    for _ in 0..guard_samples {
        smpl.extend_from_slice(&0_i16.to_le_bytes());
    }
    let mut sdta = Vec::new();
    push_chunk(&mut sdta, b"smpl", &smpl);

    let mut phdr = Vec::new();
    phdr.extend_from_slice(&fixed_str_20("Piano"));
    phdr.extend_from_slice(&0_u16.to_le_bytes());
    phdr.extend_from_slice(&0_u16.to_le_bytes());
    phdr.extend_from_slice(&0_u16.to_le_bytes());
    phdr.extend_from_slice(&0_u32.to_le_bytes());
    phdr.extend_from_slice(&0_u32.to_le_bytes());
    phdr.extend_from_slice(&0_u32.to_le_bytes());
    phdr.extend_from_slice(&fixed_str_20("EOP"));
    phdr.extend_from_slice(&0_u16.to_le_bytes());
    phdr.extend_from_slice(&0_u16.to_le_bytes());
    phdr.extend_from_slice(&1_u16.to_le_bytes());
    phdr.extend_from_slice(&0_u32.to_le_bytes());
    phdr.extend_from_slice(&0_u32.to_le_bytes());
    phdr.extend_from_slice(&0_u32.to_le_bytes());

    let mut pbag = Vec::new();
    pbag.extend_from_slice(&0_u16.to_le_bytes());
    pbag.extend_from_slice(&0_u16.to_le_bytes());
    pbag.extend_from_slice(&1_u16.to_le_bytes());
    pbag.extend_from_slice(&0_u16.to_le_bytes());

    let pmod = [0_u8; 10];
    let mut pgen = Vec::new();
    pgen.extend_from_slice(&41_u16.to_le_bytes());
    pgen.extend_from_slice(&0_u16.to_le_bytes());
    pgen.extend_from_slice(&0_u16.to_le_bytes());
    pgen.extend_from_slice(&0_u16.to_le_bytes());

    let mut inst = Vec::new();
    inst.extend_from_slice(&fixed_str_20("Inst0"));
    inst.extend_from_slice(&0_u16.to_le_bytes());
    inst.extend_from_slice(&fixed_str_20("EOI"));
    inst.extend_from_slice(&1_u16.to_le_bytes());

    let mut ibag = Vec::new();
    ibag.extend_from_slice(&0_u16.to_le_bytes());
    ibag.extend_from_slice(&0_u16.to_le_bytes());
    ibag.extend_from_slice(&1_u16.to_le_bytes());
    ibag.extend_from_slice(&0_u16.to_le_bytes());

    let imod = [0_u8; 10];
    let mut igen = Vec::new();
    igen.extend_from_slice(&53_u16.to_le_bytes());
    igen.extend_from_slice(&0_u16.to_le_bytes());
    igen.extend_from_slice(&0_u16.to_le_bytes());
    igen.extend_from_slice(&0_u16.to_le_bytes());

    let mut shdr = Vec::new();
    shdr.extend_from_slice(&fixed_str_20("Wave0"));
    shdr.extend_from_slice(&0_u32.to_le_bytes());
    shdr.extend_from_slice(&(sample_count as u32).to_le_bytes());
    shdr.extend_from_slice(&0_u32.to_le_bytes());
    shdr.extend_from_slice(&((sample_count - 1) as u32).to_le_bytes());
    shdr.extend_from_slice(&48_000_u32.to_le_bytes());
    shdr.push(60);
    shdr.push(0);
    shdr.extend_from_slice(&0_u16.to_le_bytes());
    shdr.extend_from_slice(&1_u16.to_le_bytes());
    shdr.extend_from_slice(&fixed_str_20("EOS"));
    shdr.extend_from_slice(&[0_u8; 26]);

    let mut pdta = Vec::new();
    push_chunk(&mut pdta, b"phdr", &phdr);
    push_chunk(&mut pdta, b"pbag", &pbag);
    push_chunk(&mut pdta, b"pmod", &pmod);
    push_chunk(&mut pdta, b"pgen", &pgen);
    push_chunk(&mut pdta, b"inst", &inst);
    push_chunk(&mut pdta, b"ibag", &ibag);
    push_chunk(&mut pdta, b"imod", &imod);
    push_chunk(&mut pdta, b"igen", &igen);
    push_chunk(&mut pdta, b"shdr", &shdr);

    let mut body = Vec::new();
    body.extend_from_slice(b"sfbk");
    push_list(&mut body, b"INFO", &info);
    push_list(&mut body, b"sdta", &sdta);
    push_list(&mut body, b"pdta", &pdta);

    let mut riff = Vec::new();
    push_chunk(&mut riff, b"RIFF", &body);
    riff
}

#[test]
fn valid_minimal_sf2_passes_preallocation_validator() {
    let bytes = build_minimal_valid_sf2();
    let mut cursor = Cursor::new(&bytes);
    let info = validate_sf2_reader(&mut cursor, bytes.len() as u64, MAX_SF2_BYTES)
        .expect("valid SF2 must pass");
    assert_eq!(info.version_major, 2);
    assert_eq!(info.version_minor, 1);
    assert_eq!(info.bank_name, "TestBank");
    assert_eq!(info.copyright, "MIT");
    assert_eq!(info.preset_count, 1);
    assert_eq!(info.instrument_count, 1);
    assert_eq!(info.sample_header_count, 1);
    assert_eq!(info.sample_count, 302);
}

#[test]
fn rejects_oversized_sf2_before_allocation() {
    let bytes = build_minimal_valid_sf2();
    let mut cursor = Cursor::new(&bytes);
    let err = validate_sf2_reader(&mut cursor, MAX_SF2_BYTES + 1, MAX_SF2_BYTES)
        .expect_err("must reject oversized file");
    assert!(matches!(err, Sf2Error::FileTooLarge { .. }));
}

#[test]
fn rejects_invalid_riff_magic_and_truncated_input() {
    let mut cur = Cursor::new(b"NOT_A_RIFF_FILE");
    assert!(matches!(
        validate_sf2_reader(&mut cur, 15, MAX_SF2_BYTES),
        Err(Sf2Error::InvalidRiffHeader)
    ));

    let bytes = build_minimal_valid_sf2();
    let truncated = &bytes[..bytes.len() / 2];
    let mut cur = Cursor::new(truncated);
    assert!(matches!(
        validate_sf2_reader(&mut cur, truncated.len() as u64, MAX_SF2_BYTES),
        Err(Sf2Error::TruncatedChunk { .. })
    ));
}

#[test]
fn rejects_sf3_by_version_or_ogg_magic() {
    // 1. Major version 3 in INFO.ifil
    let mut sf3_ver = build_minimal_valid_sf2();
    let ifil_pos = sf3_ver
        .windows(4)
        .position(|w| w == b"ifil")
        .expect("ifil present");
    sf3_ver[ifil_pos + 8] = 3; // version_major = 3
    let mut cur = Cursor::new(&sf3_ver);
    assert_eq!(
        validate_sf2_reader(&mut cur, sf3_ver.len() as u64, MAX_SF2_BYTES),
        Err(Sf2Error::UnsupportedSf3)
    );

    // 2. OggS magic inside sdta.smpl
    let mut sf3_ogg = build_minimal_valid_sf2();
    let smpl_pos = sf3_ogg
        .windows(4)
        .position(|w| w == b"smpl")
        .expect("smpl present");
    sf3_ogg[smpl_pos + 8..smpl_pos + 12].copy_from_slice(b"OggS");
    let mut cur = Cursor::new(&sf3_ogg);
    assert_eq!(
        validate_sf2_reader(&mut cur, sf3_ogg.len() as u64, MAX_SF2_BYTES),
        Err(Sf2Error::UnsupportedSf3)
    );
}

#[test]
fn rejects_odd_sized_chunk_and_invalid_utf8() {
    // 1. Odd-sized INFO.INAM chunk (triggers rustysynth #56 misalignment)
    let mut odd = build_minimal_valid_sf2();
    let inam_pos = odd
        .windows(4)
        .position(|w| w == b"INAM")
        .expect("INAM present");
    odd[inam_pos + 4..inam_pos + 8].copy_from_slice(&9_u32.to_le_bytes());
    let mut cur = Cursor::new(&odd);
    assert!(matches!(
        validate_sf2_reader(&mut cur, odd.len() as u64, MAX_SF2_BYTES),
        Err(Sf2Error::OddSizedChunk { .. })
    ));

    // 2. Invalid UTF-8 bytes in INFO.INAM (would panic in rustysynth binary_reader.rs:115)
    let mut bad_utf8 = build_minimal_valid_sf2();
    let inam_pos = bad_utf8
        .windows(4)
        .position(|w| w == b"INAM")
        .expect("INAM present");
    bad_utf8[inam_pos + 8] = 0xFF;
    bad_utf8[inam_pos + 9] = 0xFE;
    let mut cur = Cursor::new(&bad_utf8);
    assert!(matches!(
        validate_sf2_reader(&mut cur, bad_utf8.len() as u64, MAX_SF2_BYTES),
        Err(Sf2Error::InvalidUtf8String { .. })
    ));
}

#[test]
fn rejects_out_of_bounds_sample_header_and_metadata_bomb() {
    // Out-of-bounds shdr.end
    let mut oob = build_minimal_valid_sf2();
    let shdr_pos = oob
        .windows(4)
        .position(|w| w == b"shdr")
        .expect("shdr present");
    // payload starts at shdr_pos + 8; s_end is at +24
    oob[shdr_pos + 8 + 24..shdr_pos + 8 + 28].copy_from_slice(&999_999_u32.to_le_bytes());
    let mut cur = Cursor::new(&oob);
    assert!(matches!(
        validate_sf2_reader(&mut cur, oob.len() as u64, MAX_SF2_BYTES),
        Err(Sf2Error::InvalidSampleHeader { .. })
    ));

    // Zero sample_rate
    let mut zero_sr = build_minimal_valid_sf2();
    let shdr_pos = zero_sr
        .windows(4)
        .position(|w| w == b"shdr")
        .expect("shdr present");
    zero_sr[shdr_pos + 8 + 36..shdr_pos + 8 + 40].copy_from_slice(&0_u32.to_le_bytes());
    let mut cur = Cursor::new(&zero_sr);
    assert!(matches!(
        validate_sf2_reader(&mut cur, zero_sr.len() as u64, MAX_SF2_BYTES),
        Err(Sf2Error::InvalidSampleHeader { .. })
    ));
}

#[test]
fn sha256_and_file_validation_detect_tampering() {
    let bytes = build_minimal_valid_sf2();
    let expected = sha256_hex_bytes(&bytes);
    assert_eq!(expected.len(), 64);

    let tmp_path =
        std::env::temp_dir().join(format!("rp_synth_sf2_test_{}.sf2", std::process::id()));
    std::fs::write(&tmp_path, &bytes).expect("write temp sf2");

    let (actual_hash, actual_len) =
        sha256_file_bounded(&tmp_path, MAX_SF2_BYTES).expect("bounded hash");
    assert_eq!(actual_hash, expected);
    assert_eq!(actual_len, bytes.len() as u64);

    let (insp, hash) = validate_sf2_file(&tmp_path, Some(&expected), MAX_SF2_BYTES)
        .expect("valid file + matching sha256");
    assert_eq!(hash, expected);
    assert_eq!(insp.bank_name, "TestBank");

    let wrong = "0".repeat(64);
    let err = validate_sf2_file(&tmp_path, Some(&wrong), MAX_SF2_BYTES)
        .expect_err("wrong sha256 must fail");
    assert!(matches!(err, Sf2Error::Sha256Mismatch { .. }));

    let _ = std::fs::remove_file(&tmp_path);
}

#[test]
fn deterministic_mutation_fuzz_corpus_never_panics() {
    let base = build_minimal_valid_sf2();
    let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
    let next_u64 = |s: &mut u64| -> u64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        *s
    };

    // 256 deterministic mutations: single-byte flips, chunk-size spikes, truncations, splices.
    for case in 0..256_usize {
        let mut mutated = base.clone();
        match case % 4 {
            0 => {
                // Bit/byte flips across headers and tables
                let flips = (next_u64(&mut seed) % 6) as usize + 1;
                for _ in 0..flips {
                    let idx = (next_u64(&mut seed) as usize) % mutated.len();
                    mutated[idx] ^= (next_u64(&mut seed) & 0xFF) as u8;
                }
            }
            1 => {
                // Random truncation
                let cut = (next_u64(&mut seed) as usize) % mutated.len();
                mutated.truncate(cut);
            }
            2 => {
                // Inject huge 32-bit chunk size at random aligned offset
                if mutated.len() >= 16 {
                    let idx = ((next_u64(&mut seed) as usize) % (mutated.len() - 4)) & !3;
                    mutated[idx..idx + 4].copy_from_slice(&0x7FFF_FFFE_u32.to_le_bytes());
                }
            }
            _ => {
                // Pure pseudo-random garbage
                let len = (next_u64(&mut seed) % 512) as usize;
                mutated.clear();
                for _ in 0..len {
                    mutated.push((next_u64(&mut seed) & 0xFF) as u8);
                }
            }
        }

        let res = catch_unwind(AssertUnwindSafe(|| {
            let mut cur = Cursor::new(&mutated);
            let validated = validate_sf2_reader(&mut cur, mutated.len() as u64, MAX_SF2_BYTES);
            #[cfg(feature = "rustysynth")]
            if validated.is_ok() {
                cur.set_position(0);
                let _ = rustysynth::SoundFont::new(&mut cur);
            }
            let _ = validated;
        }));
        assert!(
            res.is_ok(),
            "fuzz mutation case {case} triggered a panic in validator or parser"
        );
    }
}

#[cfg(feature = "rustysynth")]
#[test]
fn load_validated_and_async_soundfont_work_end_to_end() {
    use rp_synth::{
        AsyncSoundFontLoad, RustySynthConfig, RustySynthEngine, load_validated_soundfont,
    };

    let bytes = rp_synth::rustysynth_backend::build_synthetic_test_sf2();
    let expected = sha256_hex_bytes(&bytes);
    let tmp_path =
        std::env::temp_dir().join(format!("rp_synth_async_test_{}.sf2", std::process::id()));
    std::fs::write(&tmp_path, &bytes).expect("write temp sf2");

    let loaded = load_validated_soundfont(&tmp_path, Some(&expected), MAX_SF2_BYTES)
        .expect("validated load must succeed");
    assert_eq!(loaded.sha256, expected);
    let _engine =
        RustySynthEngine::from_soundfont(loaded.sound_font, RustySynthConfig::new(48_000))
            .expect("engine construction");

    let handle = AsyncSoundFontLoad::spawn(tmp_path.clone(), Some(expected.clone()), MAX_SF2_BYTES);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let async_res = loop {
        if let Some(outcome) = handle.try_take() {
            break outcome;
        }
        assert!(std::time::Instant::now() < deadline, "async load timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    let validated = async_res.expect("async soundfont load must succeed");
    assert_eq!(validated.sha256, expected);

    let _ = std::fs::remove_file(&tmp_path);
}

#[test]
fn soundfont_manifest_is_valid_and_no_raw_sf2_committed() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/soundfonts");
    let manifest_path = manifest_dir.join("manifest.json");
    assert!(
        manifest_path.is_file(),
        "manifest.json must exist at {}",
        manifest_path.display()
    );

    // Rule: ZERO raw .sf2 or .sf3 files may be committed in Git.
    for entry in std::fs::read_dir(&manifest_dir).expect("read soundfonts dir") {
        let path = entry.expect("dir entry").path();
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            assert!(
                !ext.eq_ignore_ascii_case("sf2") && !ext.eq_ignore_ascii_case("sf3"),
                "raw SoundFont file MUST NOT be committed in repository: {}",
                path.display()
            );
        }
    }

    let raw = std::fs::read_to_string(&manifest_path).expect("read manifest.json");
    let doc: serde_json::Value = serde_json::from_str(&raw).expect("valid JSON");
    assert_eq!(doc["schema_version"], 1);
    assert_eq!(doc["max_size_bytes"], MAX_SF2_BYTES);
    assert!(
        doc["selected_default"].is_null(),
        "selected_default must remain null until Maintainer sonic audition"
    );

    let candidates = doc["candidates"].as_array().expect("candidates array");
    assert_eq!(candidates.len(), 2, "exactly two finalists expected");

    for cand in candidates {
        let sha = cand["sha256"].as_str().expect("sha256 string");
        assert_eq!(sha.len(), 64, "SHA-256 must be 64 hex chars");
        assert!(sha.bytes().all(|b| b.is_ascii_hexdigit()));
        let size = cand["size_bytes"].as_u64().expect("size_bytes u64");
        assert!(size > 0 && size <= MAX_SF2_BYTES);
        let license = cand["license_spdx"].as_str().expect("license_spdx");
        assert!(
            matches!(license, "MIT" | "CC0-1.0"),
            "unexpected SoundFont license: {license}"
        );
    }
}

/// Opt-in benchmark & audit for real external `.sf2` files (FluidR3_GM / MuseScore_General).
///
/// Usage:
/// `RP_BENCH_SF2=/tmp/r06-sf2/MuseScore_General.sf2 cargo test --release -p rp-synth --features rp-synth/rustysynth --test sf2_defensive bench_external_sf2 -- --ignored --nocapture`
#[cfg(feature = "rustysynth")]
#[test]
#[ignore = "requires local RP_BENCH_SF2 file path outside Git"]
fn bench_external_sf2() {
    use std::collections::BTreeSet;
    use std::time::Instant;

    use rp_core::{Channel, Note, Velocity};
    use rp_synth::{RustySynthConfig, RustySynthEngine, SynthEngine, load_validated_soundfont};

    let path = std::env::var("RP_BENCH_SF2").expect("set RP_BENCH_SF2 to a local .sf2 path");
    let path = PathBuf::from(path);

    let t0 = Instant::now();
    let (insp, sha) = validate_sf2_file(&path, None, MAX_SF2_BYTES).expect("validate_sf2_file");
    let validate_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t1 = Instant::now();
    let loaded = load_validated_soundfont(&path, Some(&sha), MAX_SF2_BYTES)
        .expect("load_validated_soundfont");
    let total_load_ms = t1.elapsed().as_secs_f64() * 1000.0;

    let sf = &loaded.sound_font;
    let mut gm_bank0: BTreeSet<i32> = BTreeSet::new();
    let mut percussion_kits: BTreeSet<i32> = BTreeSet::new();
    for preset in sf.get_presets() {
        let bank = preset.get_bank_number();
        let patch = preset.get_patch_number();
        if bank == 0 && (0..128).contains(&patch) {
            gm_bank0.insert(patch);
        } else if bank == 128 {
            percussion_kits.insert(patch);
        }
    }

    let wave_bytes = std::mem::size_of_val(sf.get_wave_data());
    println!("=== SF2 AUDIT: {} ===", path.display());
    println!("size_bytes: {}", insp.file_size_bytes);
    println!("sha256: {sha}");
    println!("version: {}.{}", insp.version_major, insp.version_minor);
    println!("INAM: {:?}", insp.bank_name);
    println!("ICOP: {:?}", insp.copyright);
    println!(
        "counts: presets={} instruments={} shdr={} smpl_samples={} wave_ram_mib={:.2}",
        insp.preset_count,
        insp.instrument_count,
        insp.sample_header_count,
        insp.sample_count,
        wave_bytes as f64 / (1024.0 * 1024.0)
    );
    println!(
        "gm1_coverage: bank0={}/128 percussion_bank128_kits={}",
        gm_bank0.len(),
        percussion_kits.len()
    );
    println!("timings: validate_only={validate_ms:.1} ms | validate+parse={total_load_ms:.1} ms");

    // Render 1.0 s of 48 kHz stereo audio in 64-frame blocks (750 blocks) across
    // 64, 128, and 256 active voices with reverb+chorus ON vs OFF.
    for reverb_chorus in [true, false] {
        for voices in [64_usize, 128, 256] {
            let cfg = RustySynthConfig {
                sample_rate: 48_000,
                block_size: 64,
                maximum_polyphony: voices,
                enable_reverb_and_chorus: reverb_chorus,
            };
            let mut engine =
                RustySynthEngine::from_soundfont(sf.clone(), cfg).expect("engine init");
            // Spread `voices` notes across melodic channels (skipping Ch. 9 percussion)
            let mut triggered = 0_usize;
            for ch_idx in 0_u8..16 {
                if ch_idx == 9 {
                    continue;
                }
                let ch = Channel::new(ch_idx).expect("ch");
                for step in 0_u8..24 {
                    if triggered >= voices {
                        break;
                    }
                    let note = Note::new(36 + (step * 2) % 60).expect("note");
                    let vel = Velocity::new(96).expect("vel");
                    engine.note_on(ch, note, vel);
                    triggered += 1;
                }
            }
            let mut out = vec![0.0_f32; 64 * 2];
            let render_t0 = Instant::now();
            let mut peak = 0.0_f32;
            for _ in 0..750 {
                engine.render(&mut out, 64);
                for &s in &out {
                    let a = s.abs();
                    if a > peak {
                        peak = a;
                    }
                }
            }
            let render_ms = render_t0.elapsed().as_secs_f64() * 1000.0;
            let cpu_pct = (render_ms / 1000.0) * 100.0;
            println!(
                "render_1s_48khz: reverb_chorus={reverb_chorus:<5} voices={voices:<3} time={render_ms:>6.2} ms (CPU={cpu_pct:>5.2}% of 1 core, peak={peak:.3})"
            );
        }
    }
}
