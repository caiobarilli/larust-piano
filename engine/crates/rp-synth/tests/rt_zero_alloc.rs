//! Real-time zero-allocation proof (`dhat`, `MIT OR Apache-2.0`) and worst-case
//! `recover_all`/`sweep` latency benchmark (`ADR 0011` R06.1).
//!
//! Uses `dhat::Alloc` strictly in `[dev-dependencies]` so the workspace keeps
//! `unsafe_code = "forbid"` with zero `unsafe` blocks in our codebase.

#![cfg(feature = "rustysynth")]

use std::io::Cursor;
use std::sync::Arc;
use std::time::Instant;

use rp_core::{
    Channel, ControlValue, MidiEvent, MidiMessage, Note, Pedal, PitchBend, Program, TimestampUs,
    Velocity,
};
use rp_midi::spsc;
use rp_synth::rustysynth_backend::build_synthetic_test_sf2;
use rp_synth::{
    ProgramTable, ReleaseMode, RustySynthConfig, RustySynthEngine, SynthEngine, pump_with_programs,
    recover_all,
};

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

#[test]
fn rt_hot_path_zero_allocations_and_recovery_worst_case_latency() {
    let _profiler = dhat::Profiler::builder().testing().build();

    // Off-thread setup (allocations permitted here).
    let sf_bytes = build_synthetic_test_sf2();
    let mut cursor = Cursor::new(sf_bytes);
    let sf = Arc::new(rustysynth::SoundFont::new(&mut cursor).expect("synthetic sf2 loads"));
    let mut engine = RustySynthEngine::from_soundfont(sf, RustySynthConfig::new(48_000))
        .expect("synthesizer builds");

    let (producer, consumer) = spsc::new(2048).expect("valid capacity");
    let mut programs = ProgramTable::new();
    let mut out = vec![0.0_f32; 4096 * 2];

    let ch0 = Channel::new(0).expect("valid");
    let ch9 = Channel::PERCUSSION;
    let c4 = Note::new(60).expect("valid");
    let e4 = Note::new(64).expect("valid");
    let vel = Velocity::new(100).expect("valid");

    // Warm up one render pass so any lazy std internals are settled.
    engine.render(&mut out[..128], 64);

    // === CRITICAL SECTION: REAL-TIME AUDIO THREAD PATH (0 ALLOCATIONS ALLOWED) ===
    let before = dhat::HeapStats::get();

    engine.program_change(ch0, Program::new(40).expect("valid"));
    engine.pitch_bend(ch0, PitchBend::new(10_000).expect("valid"));
    engine.control_change(ch0, Pedal::CC_SUSTAIN, ControlValue::new(127).expect("v"));
    engine.control_change(ch0, Pedal::CC_SOSTENUTO, ControlValue::new(127).expect("v"));
    engine.control_change(ch0, Pedal::CC_SOFT, ControlValue::new(127).expect("v"));
    engine.note_on(ch0, c4, vel);
    engine.note_on(ch0, e4, vel);
    engine.note_on(ch9, Note::new(36).expect("v"), vel);
    engine.note_off(ch0, c4);
    engine.note_on(ch0, e4, Velocity::new(0).expect("v")); // normalized zero-vel NoteOn

    // Variable & odd callback sizes (simulating ALSA/WASAPI/CoreAudio buffers).
    for frames in [1_usize, 17, 63, 64, 65, 144, 256, 480, 512, 1024] {
        engine.render(&mut out[..frames * 2], frames);
    }

    engine.control_change(ch0, Pedal::CC_SOSTENUTO, ControlValue::new(0).expect("v"));
    engine.control_change(ch0, Pedal::CC_SUSTAIN, ControlValue::new(0).expect("v"));
    engine.note_off_all(ReleaseMode::Natural);
    engine.render(&mut out[..512], 256);
    engine.note_off_all(ReleaseMode::Immediate);

    // Saturate the 2048-slot SPSC ring and measure worst-case recover_all/sweep.
    for i in 0_u64..2060 {
        let msg = MidiMessage::NoteOn {
            channel: Channel::new((i % 16) as u8).expect("v"),
            note: Note::new((i % 128) as u8).expect("v"),
            velocity: vel,
        };
        let _ = producer.push(MidiEvent::new(TimestampUs::from_micros(i), msg));
    }

    // Saturate voices up to polyphony limit before recovery sweep.
    for i in 0_u8..128 {
        engine.note_on(
            Channel::new(i % 16).expect("v"),
            Note::new(i).expect("v"),
            vel,
        );
    }

    let t0 = Instant::now();
    let stats = recover_all(&consumer, &mut engine);
    let recover_us = t0.elapsed().as_micros();

    // Also exercise pump_with_programs end-to-end in RT path.
    let _ = producer.push(MidiEvent::new(
        TimestampUs::from_micros(9999),
        MidiMessage::ProgramChange {
            channel: ch0,
            program: Program::new(40).expect("v"),
        },
    ));
    let _outcome = pump_with_programs(&consumer, &mut engine, &mut programs, 64);

    let after = dhat::HeapStats::get();
    // === END CRITICAL SECTION ===

    let alloc_blocks = after.total_blocks - before.total_blocks;
    let alloc_bytes = after.total_bytes - before.total_bytes;

    assert!(stats.cleared, "recovery must clear pending loss ledger");
    assert_eq!(stats.discarded, 2048, "all 2048 stale slots drained");
    assert_eq!(stats.notes_off, 2048, "all 16x128 notes swept");
    assert_eq!(
        alloc_blocks, 0,
        "RT path allocated {alloc_blocks} blocks ({alloc_bytes} bytes) — forbidden by ADR 0011!"
    );

    // Print measured worst-case recover_all/sweep latency (visible with --nocapture).
    eprintln!(
        "[OBS R06.1] RT allocs: {alloc_blocks} blocks ({alloc_bytes} B) | \
         worst-case recover_all/sweep (2048 ring + 128 active voices + 2048 note_off + reset): \
         {recover_us} us"
    );
}
