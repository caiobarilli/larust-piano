//! ADR 0012 — Increment 1: Headless & live baseline diagnostic CLI (`rp-audio-baseline`).
//!
//! Measures without altering synthesis, gain staging, WASAPI buffers, or SPSC:
//! 1. SoundFont gain staging (Peak dBFS, True Peak dBTP, RMS dBFS, LUFS BS.1770-4, clipping).
//! 2. 10-second prolonged silence / denormal stability with reverb enabled (NaN, Inf, subnormals, CPU ratio).
//! 3. Instrumentation overhead (uninstrumented vs instrumented RT callback).
//! 4. Headless `MIDI -> SPSC -> callback` internal software latency.
//! 5. Optional live OS audio backend (`--live-audio`, requires `audio-output` feature) to observe
//!    effective WASAPI/ALSA/CoreAudio buffer sizes, callback tail latency, deadline misses, and underruns.

use std::env;
use std::io::Cursor;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Instant;

use rp_core::{
    Channel, Clock, ControlValue, MidiEvent, MidiMessage, MonotonicClock, Note, Pedal, Velocity,
};
use rp_midi::spsc;
use rp_synth::rustysynth_backend::build_synthetic_test_sf2;
use rp_synth::{
    AudioTelemetry, MAX_SF2_BYTES, MasterGainControl, MasterGainProcessor, NullSynth, ProgramTable,
    RustySynthConfig, RustySynthEngine, SynthEngine, analyze_interleaved_stereo, format_db,
    load_validated_soundfont, render_stereo_callback, render_stereo_callback_instrumented,
};

const MUSESCORE_SHA256: &str = "ee51d2c4b1525e70f19a45909c4fd7a2e26d91d115fa89dbf5a6bc413d8b9bf3";
const FLUIDR3_SHA256: &str = "74594e8f4250680adf590507a306655a299935343583256f3b722c48a1bc1cb0";
const DEFAULT_SAMPLE_RATE: u32 = 48_000;
const BLOCK_FRAMES: usize = 256;

fn usage() {
    eprintln!(
        "rp-audio-baseline — ADR 0012 Increment 1 diagnostic & baseline harness\n\
         \n\
         Usage:\n\
         \x20 rp-audio-baseline --sf2 <path.sf2> [--expected-sha256 <hex>] [--sample-rate 48000]\n\
         \x20 rp-audio-baseline --synthetic [--sample-rate 48000]\n\
         \x20 rp-audio-baseline --bench-overhead [--iterations 50000]\n\
         \x20 rp-audio-baseline --bench-spsc [--events 10000] [--block-frames 256]\n\
         \x20 rp-audio-baseline --live-audio [--seconds 15] [--sf2 <path.sf2>]\n\
         \x20 rp-audio-baseline --inspect-preset0 <path.sf2> [--note 60]\n\
         \x20 rp-audio-baseline --eval-limiter (<path.sf2> | --synthetic) [--sample-rate 48000]\n\
         \x20 rp-audio-baseline --bench-inc4 (<path.sf2> | --synthetic) [--callbacks 1000] [--sample-rate 48000]"
    );
}

fn percentile_u64(sorted: &[u64], pct: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = ((pct / 100.0) * (sorted.len() - 1) as f64).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

fn render_frames(engine: &mut RustySynthEngine, total_frames: usize) -> Vec<f32> {
    let mut out = vec![0.0_f32; total_frames * 2];
    let mut done = 0;
    while done < total_frames {
        let n = (total_frames - done).min(BLOCK_FRAMES);
        engine.render(&mut out[done * 2..(done + n) * 2], n);
        done += n;
    }
    out
}

fn run_soundfont_suite(
    label: &str,
    sf: Arc<rustysynth::SoundFont>,
    sample_rate: u32,
) -> Result<(), String> {
    let ch0 = Channel::new(0).expect("valid");

    println!("## Gain Staging & Volume Baseline — {label} ({sample_rate} Hz)\n");
    println!(
        "Methodology: Peak (dBFS), True Peak (dBTP, 4x polyphase Blackman-sinc 48-tap FIR), \
         RMS (dBFS, stereo combined), LUFS (ITU-R BS.1770-4 K-weighted, 400 ms / 75% overlap, \
         -70 LUFS abs / -10 LU rel gates), zero synthesis/gain modifications.\n"
    );
    println!(
        "| Scenario | Peak (dBFS) | True Peak (dBTP) | RMS (dBFS) | LUFS Int | LUFS Mom Max | Sample Clips | TP Clips | NaN | Inf | Subnormals |"
    );
    println!("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");

    let print_row = |name: &str, buf: &[f32]| {
        let a = analyze_interleaved_stereo(buf, sample_rate);
        println!(
            "| {name} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            format_db(a.peak_dbfs),
            format_db(a.true_peak_dbtp),
            format_db(a.rms_dbfs),
            format_db(a.lufs_integrated),
            format_db(a.lufs_momentary_max),
            a.sample_clips,
            a.true_peak_clips,
            a.nan_samples,
            a.inf_samples,
            a.subnormal_samples
        );
    };

    // 1. Isolated C4 across velocities.
    for vel_raw in [1_u8, 4, 8, 16, 32, 64, 96, 112, 127] {
        let mut engine =
            RustySynthEngine::from_soundfont(Arc::clone(&sf), RustySynthConfig::new(sample_rate))
                .map_err(|e| e.to_string())?;
        let note = Note::new(60).expect("valid");
        let vel = Velocity::new(vel_raw).expect("valid");
        engine.note_on(ch0, note, vel);
        let mut buf = render_frames(&mut engine, (sample_rate as usize * 3) / 2);
        engine.note_off(ch0, note);
        buf.extend_from_slice(&render_frames(&mut engine, sample_rate as usize / 2));
        print_row(&format!("Isolated C4 (MIDI 60) vel={vel_raw}"), &buf);
    }

    // 2. Isolated A4 reference velocities.
    for vel_raw in [16_u8, 64, 127] {
        let mut engine =
            RustySynthEngine::from_soundfont(Arc::clone(&sf), RustySynthConfig::new(sample_rate))
                .map_err(|e| e.to_string())?;
        let note = Note::new(69).expect("valid");
        let vel = Velocity::new(vel_raw).expect("valid");
        engine.note_on(ch0, note, vel);
        let mut buf = render_frames(&mut engine, (sample_rate as usize * 3) / 2);
        engine.note_off(ch0, note);
        buf.extend_from_slice(&render_frames(&mut engine, sample_rate as usize / 2));
        print_row(&format!("Isolated A4 (MIDI 69) vel={vel_raw}"), &buf);
    }

    // 3. Dense 10-note chord with sustain (CC64=127).
    let dense_chord = [36_u8, 43, 48, 52, 55, 59, 62, 66, 69, 72];
    for vel_raw in [64_u8, 100, 127] {
        let mut engine =
            RustySynthEngine::from_soundfont(Arc::clone(&sf), RustySynthConfig::new(sample_rate))
                .map_err(|e| e.to_string())?;
        engine.control_change(ch0, Pedal::CC_SUSTAIN, ControlValue::new(127).expect("v"));
        let vel = Velocity::new(vel_raw).expect("valid");
        for &n in &dense_chord {
            engine.note_on(ch0, Note::new(n).expect("v"), vel);
        }
        let mut buf = render_frames(&mut engine, (sample_rate as usize * 5) / 2);
        for &n in &dense_chord {
            engine.note_off(ch0, Note::new(n).expect("v"));
        }
        engine.control_change(ch0, Pedal::CC_SUSTAIN, ControlValue::new(0).expect("v"));
        buf.extend_from_slice(&render_frames(&mut engine, sample_rate as usize / 2));
        print_row(
            &format!("10-note dense chord + sustain vel={vel_raw}"),
            &buf,
        );
    }

    // 4. Stress: 3x repeated 10-note dense chord with sustain held (30 voices).
    for vel_raw in [100_u8, 127] {
        let mut engine =
            RustySynthEngine::from_soundfont(Arc::clone(&sf), RustySynthConfig::new(sample_rate))
                .map_err(|e| e.to_string())?;
        engine.control_change(ch0, Pedal::CC_SUSTAIN, ControlValue::new(127).expect("v"));
        let vel = Velocity::new(vel_raw).expect("valid");
        let mut buf = Vec::new();
        for _ in 0..3 {
            for &n in &dense_chord {
                engine.note_on(ch0, Note::new(n).expect("v"), vel);
            }
            buf.extend_from_slice(&render_frames(&mut engine, sample_rate as usize / 2));
        }
        buf.extend_from_slice(&render_frames(&mut engine, sample_rate as usize));
        print_row(
            &format!("3x repeated 10-note chord + sustain (30v) vel={vel_raw}"),
            &buf,
        );
    }

    println!();
    run_denormal_silence_test(label, sf, sample_rate)?;
    Ok(())
}

fn run_denormal_silence_test(
    label: &str,
    sf: Arc<rustysynth::SoundFont>,
    sample_rate: u32,
) -> Result<(), String> {
    let mut cfg = RustySynthConfig::new(sample_rate);
    cfg.enable_reverb_and_chorus = true;
    let mut engine = RustySynthEngine::from_soundfont(sf, cfg).map_err(|e| e.to_string())?;

    let ch0 = Channel::new(0).expect("valid");
    let chord = [48_u8, 52, 55, 60, 64, 67, 71, 76];
    let vel = Velocity::new(100).expect("valid");
    let mut block = vec![0.0_f32; BLOCK_FRAMES * 2];

    // Warm-up 16 blocks.
    for _ in 0..16 {
        engine.render(&mut block, BLOCK_FRAMES);
    }

    // Phase A: 1.0 s active chord with sustain + reverb.
    engine.control_change(ch0, Pedal::CC_SUSTAIN, ControlValue::new(127).expect("v"));
    for &n in &chord {
        engine.note_on(ch0, Note::new(n).expect("v"), vel);
    }
    let blocks_1s = (sample_rate as usize).div_ceil(BLOCK_FRAMES);
    let mut active_ns = Vec::with_capacity(blocks_1s);
    for _ in 0..blocks_1s {
        let t0 = Instant::now();
        engine.render(&mut block, BLOCK_FRAMES);
        active_ns.push(t0.elapsed().as_nanos() as u64);
    }

    // Release sustain & all notes, render 1.0 s decay.
    for &n in &chord {
        engine.note_off(ch0, Note::new(n).expect("v"));
    }
    engine.control_change(ch0, Pedal::CC_SUSTAIN, ControlValue::new(0).expect("v"));
    for _ in 0..blocks_1s {
        engine.render(&mut block, BLOCK_FRAMES);
    }

    // Phase B: 10.0 s prolonged silence with reverb active.
    let blocks_10s = blocks_1s * 10;
    let mut silence_ns = Vec::with_capacity(blocks_10s);
    let mut per_sec_mean_us = [0.0_f64; 10];
    let mut nan_count = 0_u64;
    let mut inf_count = 0_u64;
    let mut subnormal_count = 0_u64;
    let mut max_abs_silence = 0.0_f32;

    for sec_mean in &mut per_sec_mean_us {
        let mut sec_sum_ns = 0_u64;
        for _ in 0..blocks_1s {
            let t0 = Instant::now();
            engine.render(&mut block, BLOCK_FRAMES);
            let elapsed_ns = t0.elapsed().as_nanos() as u64;
            silence_ns.push(elapsed_ns);
            sec_sum_ns = sec_sum_ns.saturating_add(elapsed_ns);

            for &s in &block {
                if s.is_nan() {
                    nan_count += 1;
                } else if s.is_infinite() {
                    inf_count += 1;
                } else {
                    if s.is_subnormal() {
                        subnormal_count += 1;
                    }
                    let a = s.abs();
                    if a > max_abs_silence {
                        max_abs_silence = a;
                    }
                }
            }
        }
        *sec_mean = (sec_sum_ns as f64 / blocks_1s as f64) / 1_000.0;
    }

    let active_mean_us = (active_ns.iter().sum::<u64>() as f64 / active_ns.len() as f64) / 1_000.0;
    let silence_mean_us =
        (silence_ns.iter().sum::<u64>() as f64 / silence_ns.len() as f64) / 1_000.0;
    active_ns.sort_unstable();
    silence_ns.sort_unstable();

    let ratio = if active_mean_us > 0.0 {
        silence_mean_us / active_mean_us
    } else {
        0.0
    };

    println!("## 10-Second Prolonged Silence & Denormal Check — {label} (Reverb ON)\n");
    println!("| Metric | Value |");
    println!("| --- | --- |");
    println!(
        "| Block size / sample rate | {BLOCK_FRAMES} frames @ {sample_rate} Hz (budget {:.1} us) |",
        (BLOCK_FRAMES as f64 * 1_000_000.0) / f64::from(sample_rate)
    );
    println!(
        "| Active phase (1 s, 8-note chord) mean / p50 / p99 / max (us) | {:.2} / {:.2} / {:.2} / {:.2} |",
        active_mean_us,
        percentile_u64(&active_ns, 50.0) as f64 / 1_000.0,
        percentile_u64(&active_ns, 99.0) as f64 / 1_000.0,
        *active_ns.last().unwrap_or(&0) as f64 / 1_000.0,
    );
    println!(
        "| Silence phase (10 s) mean / p50 / p99 / p99.9 / max (us) | {:.2} / {:.2} / {:.2} / {:.2} / {:.2} |",
        silence_mean_us,
        percentile_u64(&silence_ns, 50.0) as f64 / 1_000.0,
        percentile_u64(&silence_ns, 99.0) as f64 / 1_000.0,
        percentile_u64(&silence_ns, 99.9) as f64 / 1_000.0,
        *silence_ns.last().unwrap_or(&0) as f64 / 1_000.0,
    );
    println!(
        "| Ratio CPU_silence / CPU_active (ADR 0012 target < 1.20x) | {:.3}x |",
        ratio
    );
    println!(
        "| Silence NaN / Inf / Subnormal samples | {nan_count} / {inf_count} / {subnormal_count} |"
    );
    println!("| Silence max |sample| | {:.3e} |", max_abs_silence);
    println!(
        "| Per-second silence mean CPU (s1..s10, us) | {} |\n",
        per_sec_mean_us
            .iter()
            .map(|v| format!("{v:.1}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(())
}

fn run_overhead_bench(iterations: usize) -> Result<(), String> {
    let (_prod_u, cons_u) = spsc::new(64).map_err(|e| e.to_string())?;
    let (_prod_i, cons_i) = spsc::new(64).map_err(|e| e.to_string())?;
    let mut null_u = NullSynth::new(DEFAULT_SAMPLE_RATE);
    let mut null_i = NullSynth::new(DEFAULT_SAMPLE_RATE);
    let mut prog_u = ProgramTable::new();
    let mut prog_i = ProgramTable::new();
    let mut out = vec![0.0_f32; BLOCK_FRAMES * 2];
    let tel_null = AudioTelemetry::new(MonotonicClock::new(), DEFAULT_SAMPLE_RATE, 2);

    // Warm-up.
    for _ in 0..1_000 {
        render_stereo_callback(&cons_u, &mut null_u, &mut prog_u, &mut out, BLOCK_FRAMES);
        render_stereo_callback_instrumented(
            &cons_i,
            &mut null_i,
            &mut prog_i,
            &mut out,
            BLOCK_FRAMES,
            &tel_null,
        );
    }

    let t0 = Instant::now();
    for _ in 0..iterations {
        render_stereo_callback(&cons_u, &mut null_u, &mut prog_u, &mut out, BLOCK_FRAMES);
    }
    let null_uninst_ns = t0.elapsed().as_nanos() as f64 / iterations as f64;

    let t1 = Instant::now();
    for _ in 0..iterations {
        render_stereo_callback_instrumented(
            &cons_i,
            &mut null_i,
            &mut prog_i,
            &mut out,
            BLOCK_FRAMES,
            &tel_null,
        );
    }
    let null_inst_ns = t1.elapsed().as_nanos() as f64 / iterations as f64;
    let delta_ns = (null_inst_ns - null_uninst_ns).max(0.0);

    // Also measure against synthetic RustySynthEngine with 1 active note.
    let sf_bytes = build_synthetic_test_sf2();
    let mut cursor = Cursor::new(sf_bytes);
    let sf = Arc::new(rustysynth::SoundFont::new(&mut cursor).map_err(|e| e.to_string())?);
    let mut rs_u = RustySynthEngine::from_soundfont(
        Arc::clone(&sf),
        RustySynthConfig::new(DEFAULT_SAMPLE_RATE),
    )
    .map_err(|e| e.to_string())?;
    let mut rs_i = RustySynthEngine::from_soundfont(sf, RustySynthConfig::new(DEFAULT_SAMPLE_RATE))
        .map_err(|e| e.to_string())?;
    let ch0 = Channel::new(0).expect("valid");
    let a4 = Note::new(69).expect("valid");
    let vel = Velocity::new(100).expect("valid");
    rs_u.note_on(ch0, a4, vel);
    rs_i.note_on(ch0, a4, vel);
    let tel_rs = AudioTelemetry::new(MonotonicClock::new(), DEFAULT_SAMPLE_RATE, 2);

    let rs_iters = (iterations / 10).max(2_000);
    let t2 = Instant::now();
    for _ in 0..rs_iters {
        render_stereo_callback(&cons_u, &mut rs_u, &mut prog_u, &mut out, BLOCK_FRAMES);
    }
    let rs_uninst_ns = t2.elapsed().as_nanos() as f64 / rs_iters as f64;

    let t3 = Instant::now();
    for _ in 0..rs_iters {
        render_stereo_callback_instrumented(
            &cons_i,
            &mut rs_i,
            &mut prog_i,
            &mut out,
            BLOCK_FRAMES,
            &tel_rs,
        );
    }
    let rs_inst_ns = t3.elapsed().as_nanos() as f64 / rs_iters as f64;

    let budget_256_ns = (BLOCK_FRAMES as f64 * 1e9) / f64::from(DEFAULT_SAMPLE_RATE);
    println!("## Instrumentation Overhead Quantification (`AudioTelemetry`)\n");
    println!(
        "| Benchmark | Uninstrumented (ns/cb) | Instrumented (ns/cb) | Delta (ns/cb) | % of 256f@48kHz budget (5.33 ms) |"
    );
    println!("| --- | ---: | ---: | ---: | ---: |");
    println!(
        "| NullSynth ({iterations} callbacks) | {:.1} | {:.1} | {:.1} | {:.5}% |",
        null_uninst_ns,
        null_inst_ns,
        delta_ns,
        (delta_ns / budget_256_ns) * 100.0
    );
    println!(
        "| RustySynth synthetic 1-note ({rs_iters} callbacks) | {:.1} | {:.1} | {:+.1} | {:.5}% |\n",
        rs_uninst_ns,
        rs_inst_ns,
        rs_inst_ns - rs_uninst_ns,
        ((rs_inst_ns - rs_uninst_ns).max(0.0) / budget_256_ns) * 100.0
    );
    Ok(())
}

fn run_spsc_pipeline_bench(events: usize, block_frames: usize) -> Result<(), String> {
    let clock = MonotonicClock::new();
    let (producer, consumer) = spsc::new(spsc::DEFAULT_CAPACITY).map_err(|e| e.to_string())?;
    let sf_bytes = build_synthetic_test_sf2();
    let mut cursor = Cursor::new(sf_bytes);
    let sf = Arc::new(rustysynth::SoundFont::new(&mut cursor).map_err(|e| e.to_string())?);
    let mut engine =
        RustySynthEngine::from_soundfont(sf, RustySynthConfig::new(DEFAULT_SAMPLE_RATE))
            .map_err(|e| e.to_string())?;
    let mut programs = ProgramTable::new();
    let mut out = vec![0.0_f32; block_frames * 2];
    let telemetry = AudioTelemetry::new(clock.clone(), DEFAULT_SAMPLE_RATE, 2);
    let ch0 = Channel::new(0).expect("valid");

    for i in 0..events {
        let note = Note::new((36 + (i % 48)) as u8).expect("valid");
        let vel = Velocity::new(if i % 2 == 0 { 100 } else { 0 }).expect("valid");
        let ev = MidiEvent::new(
            clock.now_us(),
            MidiMessage::NoteOn {
                channel: ch0,
                note,
                velocity: vel,
            },
        );
        let _ = producer.push(ev);
        render_stereo_callback_instrumented(
            &consumer,
            &mut engine,
            &mut programs,
            &mut out,
            block_frames,
            &telemetry,
        );
    }

    let snap = telemetry.snapshot();
    println!(
        "{}",
        snap.format_markdown("headless SPSC -> RustySynth synthetic")
    );
    Ok(())
}

#[cfg(feature = "audio-output")]
fn run_live_audio(seconds: u64, sf2_path: Option<PathBuf>) -> Result<(), String> {
    use std::thread;
    use std::time::Duration;

    use rp_synth::{AudioOutput, AudioOutputConfig, CpalAudioOutput};

    let clock = MonotonicClock::new();
    let (producer, consumer) = spsc::new(spsc::DEFAULT_CAPACITY).map_err(|e| e.to_string())?;
    let telemetry = AudioTelemetry::new(clock.clone(), DEFAULT_SAMPLE_RATE, 2);

    let output = CpalAudioOutput::open_default_with_telemetry(
        consumer,
        Box::new(NullSynth::new(DEFAULT_SAMPLE_RATE)),
        AudioOutputConfig::default(),
        Arc::clone(&telemetry),
    )
    .map_err(|e| format!("failed to open default audio output: {e}"))?;

    let info = output.device_info().clone();
    println!(
        "Live audio device opened: {} ({} Hz, {} ch) — running for {} s...",
        info.name, info.sample_rate, info.channels, seconds
    );

    if let Some(path) = sf2_path {
        let expected = infer_manifest_sha256(&path);
        let validated =
            load_validated_soundfont(&path, expected, MAX_SF2_BYTES).map_err(|e| e.to_string())?;
        let engine = RustySynthEngine::from_soundfont(
            Arc::clone(&validated.sound_font),
            RustySynthConfig::new(info.sample_rate),
        )
        .map_err(|e| e.to_string())?;
        output
            .swap_engine(Box::new(engine))
            .map_err(|e| e.to_string())?;
        println!(
            "Loaded SoundFont: {} (SHA-256: {})",
            path.display(),
            validated.sha256
        );
    }

    let ch0 = Channel::new(0).expect("valid");
    let notes = [60_u8, 64, 67, 72];
    let ticks = seconds.saturating_mul(4);
    for tick in 0..ticks {
        let note = Note::new(notes[(tick as usize) % notes.len()]).expect("valid");
        let on = MidiEvent::new(
            clock.now_us(),
            MidiMessage::NoteOn {
                channel: ch0,
                note,
                velocity: Velocity::new(90).expect("valid"),
            },
        );
        let _ = producer.push(on);
        thread::sleep(Duration::from_millis(125));
        let off = MidiEvent::new(
            clock.now_us(),
            MidiMessage::NoteOff {
                channel: ch0,
                note,
                velocity: Velocity::new(0).expect("valid"),
            },
        );
        let _ = producer.push(off);
        thread::sleep(Duration::from_millis(125));
    }

    let snap = telemetry.snapshot();
    drop(output);
    println!(
        "{}",
        snap.format_markdown(&format!("live OS backend: {}", info.name))
    );
    Ok(())
}

#[cfg(not(feature = "audio-output"))]
fn run_live_audio(_seconds: u64, _sf2_path: Option<PathBuf>) -> Result<(), String> {
    Err(
        "--live-audio requires compiling rp-synth with --features rustysynth,audio-output"
            .to_string(),
    )
}

fn infer_manifest_sha256(path: &std::path::Path) -> Option<&'static str> {
    match path.file_name().and_then(|n| n.to_str()) {
        Some("MuseScore_General.sf2") => Some(MUSESCORE_SHA256),
        Some("FluidR3_GM.sf2") => Some(FLUIDR3_SHA256),
        _ => None,
    }
}

fn parse_u64_flag(args: &[String], flag: &str, default: u64) -> Result<u64, String> {
    if let Some(pos) = args.iter().position(|a| a == flag) {
        let raw = args
            .get(pos + 1)
            .ok_or_else(|| format!("missing value for {flag}"))?;
        raw.parse::<u64>()
            .map_err(|_| format!("invalid integer for {flag}: {raw}"))
    } else {
        Ok(default)
    }
}

fn parse_str_flag(args: &[String], flag: &str) -> Result<Option<String>, String> {
    if let Some(pos) = args.iter().position(|a| a == flag) {
        let raw = args
            .get(pos + 1)
            .ok_or_else(|| format!("missing value for {flag}"))?;
        Ok(Some(raw.clone()))
    } else {
        Ok(None)
    }
}

fn run_inspect_preset0(sf: &rustysynth::SoundFont, label: &str, note: i32) {
    println!("## Preset 0:0 Velocity-Layer Inspection — {label} (MIDI note {note})\n");
    let Some(preset) = sf
        .get_presets()
        .iter()
        .find(|p| p.get_bank_number() == 0 && p.get_patch_number() == 0)
    else {
        println!("Preset 0:0 not found in SoundFont.");
        return;
    };
    println!(
        "Preset: `{}` (bank {}, patch {})\n",
        preset.get_name(),
        preset.get_bank_number(),
        preset.get_patch_number()
    );
    println!(
        "| Preset velRange | Instrument | Inst keyRange | Inst velRange | Raw initAtten (dB) | rustysynth 0.4x atten (dB) | initFilterQ (dB) |"
    );
    println!("| --- | --- | --- | --- | ---: | ---: | ---: |");
    let instruments = sf.get_instruments();
    for pr in preset.get_regions() {
        if note < pr.get_key_range_start() || note > pr.get_key_range_end() {
            continue;
        }
        let Some(inst) = instruments.get(pr.get_instrument_id()) else {
            continue;
        };
        for ir in inst.get_regions() {
            if note < ir.get_key_range_start() || note > ir.get_key_range_end() {
                continue;
            }
            let raw_atten = pr.get_initial_attenuation() + ir.get_initial_attenuation();
            let eff_atten = 0.4 * raw_atten;
            let raw_q = pr.get_initial_filter_q() + ir.get_initial_filter_q();
            println!(
                "| {}..={} | `{}` | {}..={} | {}..={} | {:.2} | {:.2} | {:.2} |",
                pr.get_velocity_range_start(),
                pr.get_velocity_range_end(),
                inst.get_name(),
                ir.get_key_range_start(),
                ir.get_key_range_end(),
                ir.get_velocity_range_start(),
                ir.get_velocity_range_end(),
                raw_atten,
                eff_atten,
                raw_q
            );
        }
    }
    println!(
        "\nNote: rustysynth 1.3.8 discards SF2 pmod/imod modulators (soundfont_parameters.rs:58,62) \
         and applies `2*20*log10(v/127) - 0.4*initAtten - 0.5*initFilterQ` (voice.rs:139-146)."
    );
}

fn run_eval_limiter(
    label: &str,
    sf: Arc<rustysynth::SoundFont>,
    sample_rate: u32,
) -> Result<(), String> {
    let ch0 = Channel::new(0).expect("valid");
    let dense_chord = [36_u8, 43, 48, 52, 55, 59, 62, 66, 69, 72];

    println!(
        "## MasterGain Headroom & Clipping Evidence (Limiter Evaluation) — {label} ({sample_rate} Hz)\n"
    );
    println!(
        "| Scenario | MasterGain (dB) | Peak (dBFS) | True Peak (dBTP) | Sample Clips | TP Clips |"
    );
    println!("| --- | ---: | ---: | ---: | ---: | ---: |");

    for gain_db in [0.0_f32, 6.0, 12.0, 15.0, 18.0] {
        // Scenario A: Isolated C4 vel=64
        let mut eng_c4 =
            RustySynthEngine::from_soundfont(Arc::clone(&sf), RustySynthConfig::new(sample_rate))
                .map_err(|e| e.to_string())?;
        eng_c4.note_on(
            ch0,
            Note::new(60).expect("v"),
            Velocity::new(64).expect("v"),
        );
        let mut buf_c4 = render_frames(&mut eng_c4, sample_rate as usize);
        let ctrl = MasterGainControl::new();
        ctrl.set_gain_db(gain_db);
        let mut gp = MasterGainProcessor::new(Arc::clone(&ctrl), sample_rate);
        gp.process_interleaved_stereo(&mut buf_c4, sample_rate as usize);
        let a_c4 = analyze_interleaved_stereo(&buf_c4, sample_rate);
        println!(
            "| C4 isolated vel=64 | {:+.1} | {} | {} | {} | {} |",
            gain_db,
            format_db(a_c4.peak_dbfs),
            format_db(a_c4.true_peak_dbtp),
            a_c4.sample_clips,
            a_c4.true_peak_clips
        );

        // Scenario B: 10-note dense chord + sustain vel=127
        let mut eng_ch =
            RustySynthEngine::from_soundfont(Arc::clone(&sf), RustySynthConfig::new(sample_rate))
                .map_err(|e| e.to_string())?;
        eng_ch.control_change(ch0, Pedal::CC_SUSTAIN, ControlValue::new(127).expect("v"));
        for &n in &dense_chord {
            eng_ch.note_on(
                ch0,
                Note::new(n).expect("v"),
                Velocity::new(127).expect("v"),
            );
        }
        let mut buf_ch = render_frames(&mut eng_ch, sample_rate as usize * 2);
        let ctrl_ch = MasterGainControl::new();
        ctrl_ch.set_gain_db(gain_db);
        let mut gp_ch = MasterGainProcessor::new(Arc::clone(&ctrl_ch), sample_rate);
        gp_ch.process_interleaved_stereo(&mut buf_ch, sample_rate as usize * 2);
        let a_ch = analyze_interleaved_stereo(&buf_ch, sample_rate);
        println!(
            "| 10-note dense chord + sustain vel=127 | {:+.1} | {} | {} | {} | {} |",
            gain_db,
            format_db(a_ch.peak_dbfs),
            format_db(a_ch.true_peak_dbtp),
            a_ch.sample_clips,
            a_ch.true_peak_clips
        );
    }
    Ok(())
}

/// Reads Linux process RSS (`VmRSS`) and high-water mark (`VmHWM`) in KiB
/// from `/proc/self/status` (zero dependencies, 100% safe). Returns `None` on non-Linux.
fn read_linux_rss_kib() -> Option<(u64, u64)> {
    let text = std::fs::read_to_string("/proc/self/status").ok()?;
    let mut vm_rss = None;
    let mut vm_hwm = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            vm_rss = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u64>().ok());
        } else if let Some(rest) = line.strip_prefix("VmHWM:") {
            vm_hwm = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u64>().ok());
        }
    }
    Some((vm_rss?, vm_hwm.unwrap_or(vm_rss?)))
}

struct LoadedSf2Metrics {
    file_size_bytes: u64,
    load_ms: f64,
    rss_before_kib: Option<(u64, u64)>,
    rss_after_kib: Option<(u64, u64)>,
}

fn run_bench_inc4(
    label: &str,
    load: LoadedSf2Metrics,
    sf: Arc<rustysynth::SoundFont>,
    callbacks: usize,
    sample_rate: u32,
) -> Result<(), String> {
    let pcm_samples = sf.get_wave_data().len();
    let pcm_bytes = pcm_samples.saturating_mul(2);
    let presets = sf.get_presets().len();
    let instruments = sf.get_instruments().len();

    println!("# ADR 0012 Increment 4 — Comparative SoundFont & Performance Benchmark");
    println!("- **SoundFont:** {label}");
    println!(
        "- **Sample rate / block size:** {sample_rate} Hz / {BLOCK_FRAMES} frames (T_budget = {:.1} us)",
        (BLOCK_FRAMES as f64 * 1_000_000.0) / f64::from(sample_rate)
    );
    println!("- **Limiter:** disabled (per Maintainer decision)\n");

    println!("## 1. Memory Footprint & Load Time\n");
    println!("| Metric | Value |");
    println!("| --- | --- |");
    println!(
        "| SF2 file size | {:.2} MiB ({} B) |",
        load.file_size_bytes as f64 / (1024.0 * 1024.0),
        load.file_size_bytes
    );
    println!(
        "| In-memory PCM waveform (`wave_data`) | {:.2} MiB ({pcm_samples} i16 samples) |",
        pcm_bytes as f64 / (1024.0 * 1024.0)
    );
    println!("| Presets / Instruments | {presets} / {instruments} |");
    println!(
        "| Validation + SHA-256 + SoundFont load time | {:.2} ms |",
        load.load_ms
    );
    if let (Some((before_rss, _)), Some((after_rss, after_hwm))) =
        (load.rss_before_kib, load.rss_after_kib)
    {
        println!(
            "| Process RSS before / after load / delta (Linux `/proc/self/status`) | {:.1} MiB / {:.1} MiB / +{:.1} MiB (VmHWM {:.1} MiB) |",
            before_rss as f64 / 1024.0,
            after_rss as f64 / 1024.0,
            after_rss.saturating_sub(before_rss) as f64 / 1024.0,
            after_hwm as f64 / 1024.0
        );
    } else {
        println!("| Process RSS | N/A (non-Linux host) |");
    }
    println!();

    // 2. Preset 0:0 velocity layers on C4.
    run_inspect_preset0(&sf, label, 60);
    println!();

    // 3. Dynamic curve & monotonicity audit on C4 (MIDI 60).
    let ch0 = Channel::new(0).expect("valid");
    let c4 = Note::new(60).expect("valid");
    let test_vels = [1_u8, 4, 8, 16, 32, 48, 64, 80, 96, 100, 112, 127];
    println!("## 2. Dynamic Response & Monotonicity Audit — C4 (MIDI 60, Gain 0.0 dB)\n");
    println!(
        "| Velocity | Peak (dBFS) | True Peak (dBTP) | RMS (dBFS) | LUFS Int | Clips | Monotonic vs Prev |"
    );
    println!("| ---: | ---: | ---: | ---: | ---: | ---: | --- |");

    let mut prev_audible_peak: Option<(u8, f64)> = None;
    let mut inversions = 0_u32;
    let mut total_clips = 0_u64;
    for &vel_raw in &test_vels {
        let mut engine =
            RustySynthEngine::from_soundfont(Arc::clone(&sf), RustySynthConfig::new(sample_rate))
                .map_err(|e| e.to_string())?;
        engine.note_on(ch0, c4, Velocity::new(vel_raw).expect("v"));
        let buf = render_frames(&mut engine, sample_rate as usize);
        let a = analyze_interleaved_stereo(&buf, sample_rate);
        total_clips += a.sample_clips;

        let status = if !a.peak_dbfs.is_finite() {
            "silent (NON_AUDIBLE)".to_string()
        } else if let Some((pv, pp)) = prev_audible_peak {
            let delta = a.peak_dbfs - pp;
            if delta < -0.1 {
                inversions += 1;
                format!("INVERSION ({delta:+.2} dB vs v={pv})")
            } else {
                format!("OK ({delta:+.2} dB)")
            }
        } else {
            "first audible".to_string()
        };
        if a.peak_dbfs.is_finite() {
            prev_audible_peak = Some((vel_raw, a.peak_dbfs));
        }

        println!(
            "| {vel_raw} | {} | {} | {} | {} | {} | {status} |",
            format_db(a.peak_dbfs),
            format_db(a.true_peak_dbtp),
            format_db(a.rms_dbfs),
            format_db(a.lufs_integrated),
            a.sample_clips
        );
    }
    println!("\n- **Non-monotonic inversions detected:** {inversions}");
    println!("- **Total sample clips across sweep:** {total_clips}\n");

    // 4. N >= 1000 render callbacks benchmark (8-note chord + sustain, warm steady-state).
    let mut engine =
        RustySynthEngine::from_soundfont(Arc::clone(&sf), RustySynthConfig::new(sample_rate))
            .map_err(|e| e.to_string())?;
    let chord = [48_u8, 52, 55, 60, 64, 67, 71, 76];
    let mut block = vec![0.0_f32; BLOCK_FRAMES * 2];
    engine.control_change(ch0, Pedal::CC_SUSTAIN, ControlValue::new(127).expect("v"));
    for &n in &chord {
        engine.note_on(
            ch0,
            Note::new(n).expect("v"),
            Velocity::new(100).expect("v"),
        );
    }

    // Measure first cold callback separately, then warm up 31 callbacks.
    let t_cold = Instant::now();
    engine.render(&mut block, BLOCK_FRAMES);
    let cold_first_us = t_cold.elapsed().as_nanos() as f64 / 1_000.0;
    for _ in 0..31 {
        engine.render(&mut block, BLOCK_FRAMES);
    }

    let budget_us = (BLOCK_FRAMES as f64 * 1_000_000.0) / f64::from(sample_rate);
    let mut durs_ns = Vec::with_capacity(callbacks);
    let mut deadline_misses = 0_u64;
    for i in 0..callbacks {
        // Re-strike chord every 187 callbacks (~1 s) so voices remain continuously active.
        if i > 0 && i % 187 == 0 {
            for &n in &chord {
                engine.note_on(
                    ch0,
                    Note::new(n).expect("v"),
                    Velocity::new(100).expect("v"),
                );
            }
        }
        let t0 = Instant::now();
        engine.render(&mut block, BLOCK_FRAMES);
        let ns = t0.elapsed().as_nanos() as u64;
        if (ns as f64 / 1_000.0) > budget_us {
            deadline_misses += 1;
        }
        durs_ns.push(ns);
    }

    let mean_us = (durs_ns.iter().sum::<u64>() as f64 / durs_ns.len().max(1) as f64) / 1_000.0;
    durs_ns.sort_unstable();
    let p50_us = percentile_u64(&durs_ns, 50.0) as f64 / 1_000.0;
    let p99_us = percentile_u64(&durs_ns, 99.0) as f64 / 1_000.0;
    let p99_9_us = percentile_u64(&durs_ns, 99.9) as f64 / 1_000.0;
    let max_us = *durs_ns.last().unwrap_or(&0) as f64 / 1_000.0;

    println!(
        "## 3. Steady-State Render Performance (N={callbacks} callbacks, 8-note chord + sustain)\n"
    );
    println!("| Metric | Value |");
    println!("| --- | --- |");
    println!("| First cold callback (us) | {:.2} |", cold_first_us);
    println!(
        "| Warm mean / p50 / p99 / p99.9 / max (us) | {:.2} / {:.2} / {:.2} / {:.2} / {:.2} |",
        mean_us, p50_us, p99_us, p99_9_us, max_us
    );
    println!(
        "| Mean CPU load (% of {:.1} us budget) | {:.2}% |",
        budget_us,
        (mean_us / budget_us) * 100.0
    );
    println!("| Warm deadline misses (dur > T_budget) | {deadline_misses} / {callbacks} |\n");

    // 5. 10-second prolonged silence / denormal stability check.
    run_denormal_silence_test(label, sf, sample_rate)?;
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--sf2") => {
            let path = PathBuf::from(
                args.get(2)
                    .ok_or_else(|| "missing <path.sf2> for --sf2".to_string())?,
            );
            let sample_rate =
                parse_u64_flag(&args[3..], "--sample-rate", u64::from(DEFAULT_SAMPLE_RATE))? as u32;
            let explicit_sha = parse_str_flag(&args[3..], "--expected-sha256")?;
            let expected = explicit_sha
                .as_deref()
                .or_else(|| infer_manifest_sha256(&path));
            let validated = load_validated_soundfont(&path, expected, MAX_SF2_BYTES)
                .map_err(|e| e.to_string())?;
            let label = format!(
                "{} (`{}`, SHA-256 `{}`)",
                validated.inspection.bank_name,
                path.file_name().and_then(|n| n.to_str()).unwrap_or("sf2"),
                &validated.sha256[..12]
            );
            run_soundfont_suite(&label, validated.sound_font, sample_rate)
        }
        Some("--synthetic") => {
            let sample_rate =
                parse_u64_flag(&args[2..], "--sample-rate", u64::from(DEFAULT_SAMPLE_RATE))? as u32;
            let sf_bytes = build_synthetic_test_sf2();
            let mut cursor = Cursor::new(sf_bytes);
            let sf = Arc::new(rustysynth::SoundFont::new(&mut cursor).map_err(|e| e.to_string())?);
            run_soundfont_suite("SyntheticTestSF2 (in-memory sine)", sf, sample_rate)
        }
        Some("--bench-overhead") => {
            let iterations = parse_u64_flag(&args[2..], "--iterations", 50_000)? as usize;
            run_overhead_bench(iterations)
        }
        Some("--bench-spsc") => {
            let events = parse_u64_flag(&args[2..], "--events", 10_000)? as usize;
            let block_frames =
                parse_u64_flag(&args[2..], "--block-frames", BLOCK_FRAMES as u64)? as usize;
            run_spsc_pipeline_bench(events, block_frames)
        }
        Some("--live-audio") => {
            let seconds = parse_u64_flag(&args[2..], "--seconds", 15)?;
            let sf2 = parse_str_flag(&args[2..], "--sf2")?.map(PathBuf::from);
            run_live_audio(seconds, sf2)
        }
        Some("--inspect-preset0") => {
            let path = PathBuf::from(
                args.get(2)
                    .ok_or_else(|| "missing <path.sf2> for --inspect-preset0".to_string())?,
            );
            let note = parse_u64_flag(&args[3..], "--note", 60)? as i32;
            let expected = infer_manifest_sha256(&path);
            let validated = load_validated_soundfont(&path, expected, MAX_SF2_BYTES)
                .map_err(|e| e.to_string())?;
            run_inspect_preset0(&validated.sound_font, &validated.inspection.bank_name, note);
            Ok(())
        }
        Some("--eval-limiter") => {
            let target = args.get(2).ok_or_else(|| {
                "missing <path.sf2> or --synthetic for --eval-limiter".to_string()
            })?;
            let sample_rate =
                parse_u64_flag(&args[3..], "--sample-rate", u64::from(DEFAULT_SAMPLE_RATE))? as u32;
            if target == "--synthetic" {
                let sf_bytes = build_synthetic_test_sf2();
                let mut cursor = Cursor::new(sf_bytes);
                let sf =
                    Arc::new(rustysynth::SoundFont::new(&mut cursor).map_err(|e| e.to_string())?);
                run_eval_limiter("SyntheticTestSF2", sf, sample_rate)
            } else {
                let path = PathBuf::from(target);
                let expected = infer_manifest_sha256(&path);
                let validated = load_validated_soundfont(&path, expected, MAX_SF2_BYTES)
                    .map_err(|e| e.to_string())?;
                run_eval_limiter(
                    &validated.inspection.bank_name,
                    validated.sound_font,
                    sample_rate,
                )
            }
        }
        Some("--bench-inc4") => {
            let target = args
                .get(2)
                .ok_or_else(|| "missing <path.sf2> or --synthetic for --bench-inc4".to_string())?;
            let callbacks = parse_u64_flag(&args[3..], "--callbacks", 1_000)? as usize;
            let sample_rate =
                parse_u64_flag(&args[3..], "--sample-rate", u64::from(DEFAULT_SAMPLE_RATE))? as u32;
            let rss_before = read_linux_rss_kib();
            let t_load = Instant::now();
            if target == "--synthetic" {
                let sf_bytes = build_synthetic_test_sf2();
                let size = sf_bytes.len() as u64;
                let mut cursor = Cursor::new(sf_bytes);
                let sf =
                    Arc::new(rustysynth::SoundFont::new(&mut cursor).map_err(|e| e.to_string())?);
                let load_ms = t_load.elapsed().as_secs_f64() * 1_000.0;
                let rss_after = read_linux_rss_kib();
                run_bench_inc4(
                    "SyntheticTestSF2",
                    LoadedSf2Metrics {
                        file_size_bytes: size,
                        load_ms,
                        rss_before_kib: rss_before,
                        rss_after_kib: rss_after,
                    },
                    sf,
                    callbacks,
                    sample_rate,
                )
            } else {
                let path = PathBuf::from(target);
                let expected = infer_manifest_sha256(&path);
                let validated = load_validated_soundfont(&path, expected, MAX_SF2_BYTES)
                    .map_err(|e| e.to_string())?;
                let load_ms = t_load.elapsed().as_secs_f64() * 1_000.0;
                let rss_after = read_linux_rss_kib();
                let label = format!(
                    "{} (`{}`, SHA-256 `{}`)",
                    validated.inspection.bank_name,
                    path.file_name().and_then(|n| n.to_str()).unwrap_or("sf2"),
                    &validated.sha256[..12]
                );
                run_bench_inc4(
                    &label,
                    LoadedSf2Metrics {
                        file_size_bytes: validated.inspection.file_size_bytes,
                        load_ms,
                        rss_before_kib: rss_before,
                        rss_after_kib: rss_after,
                    },
                    validated.sound_font,
                    callbacks,
                    sample_rate,
                )
            }
        }
        _ => {
            usage();
            Err("invalid or missing command".to_string())
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}
