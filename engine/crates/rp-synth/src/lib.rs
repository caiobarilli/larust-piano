//! `rp-synth` — synthesis contract (`ADR 0008` D-R05.1/D-R05.2), MIDI→synth
//! recovery glue (`D-R05.6`), and real-time SoundFont 2 synthesis (`ADR 0011`).
//!
//! The `SynthEngine` trait is audio-thread-owned (`Send`, not `Sync`); MIDI
//! events reach it through the lock-free SPSC ring in `rp-midi::spsc`.

pub mod analysis;
pub mod engine;
pub mod gain;
pub mod null;
pub mod output;
pub mod recovery;
#[cfg(feature = "rustysynth")]
pub mod rustysynth_backend;
pub mod sf2;
pub mod telemetry;

pub use analysis::{AudioAnalysis, analyze_interleaved_stereo, format_db, linear_to_db};
pub use engine::{ReleaseMode, SynthEngine};
pub use gain::{
    DEFAULT_SMOOTHING_TAU_SECS, MAX_GAIN_DB, MAX_GAIN_LINEAR, MIN_GAIN_DB, MasterGainControl,
    MasterGainProcessor, compute_smoothing_alpha,
};
pub use null::NullSynth;
#[cfg(feature = "audio-output")]
pub use output::CpalAudioOutput;
pub use output::{
    AudioDeviceInfo, AudioOutput, AudioOutputConfig, AudioOutputError, BIT_MIDI, BIT_MOUSE,
    NoteSourceMask, NullAudioOutput, render_device_buffer_dual,
    render_device_buffer_dual_processed, render_stereo_callback, render_stereo_callback_dual,
    render_stereo_callback_dual_processed, render_stereo_callback_instrumented,
};
pub use recovery::{
    ProgramTable, PumpOutcome, RecoveryStats, pump, pump_with_programs,
    pump_with_programs_and_observer, recover_all,
};
#[cfg(feature = "rustysynth")]
pub use rustysynth_backend::{RustySynthConfig, RustySynthEngine, RustySynthError};
#[cfg(feature = "rustysynth")]
pub use sf2::loader::{AsyncSoundFontLoad, ValidatedSoundFont, load_validated_soundfont};
pub use sf2::{
    MAX_SF2_BYTES, SIDECAR_DIR, Sf2Error, Sf2Inspection, resolve_sidecar_soundfont,
    sha256_file_bounded, sha256_hex_bytes, validate_sf2_file, validate_sf2_reader,
};
pub use telemetry::{AudioTelemetry, AudioTelemetrySnapshot, HistogramSnapshot, LatencyHistogram};
