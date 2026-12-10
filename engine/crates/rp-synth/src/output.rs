//! Audio output contract (`ADR 0011` R06.3): `trait AudioOutput`, deterministic
//! headless [`NullAudioOutput`], zero-alloc RT callback pipeline, and optional
//! `cpal` backend (`audio-output` feature) with off-RT engine reaper.

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use rp_core::{MidiEvent, MidiMessage, Pedal, SharedVelocityConfig, VelocityConfig};
use rp_midi::spsc::SpscConsumer;

use crate::engine::SynthEngine;
use crate::gain::MasterGainProcessor;
use crate::recovery::{
    ProgramTable, PumpOutcome, pump_with_programs, pump_with_programs_and_observer, recover_all,
};
use crate::telemetry::AudioTelemetry;

/// Bitmask flag for notes held by a physical MIDI controller (`ADR 0012` Inc. 2).
pub const BIT_MIDI: u8 = 0x01;
/// Bitmask flag for notes held by the virtual keyboard mouse interaction (`ADR 0012` Inc. 2).
pub const BIT_MOUSE: u8 = 0x02;

/// Zero-allocation per-note source mask (`[u8; 128]`) merging physical MIDI and
/// virtual mouse input on the same synthesizer channel without premature `NoteOff`
/// when both sources hold the same key (`ADR 0012` Décision 1).
#[derive(Debug, Clone)]
pub struct NoteSourceMask {
    bits: [u8; 128],
}

impl Default for NoteSourceMask {
    fn default() -> Self {
        Self::new()
    }
}

impl NoteSourceMask {
    #[must_use]
    pub const fn new() -> Self {
        Self { bits: [0; 128] }
    }

    pub fn clear(&mut self) {
        self.bits = [0; 128];
    }

    #[must_use]
    pub const fn bits_for(&self, note: u8) -> u8 {
        if note < 128 {
            self.bits[note as usize]
        } else {
            0
        }
    }

    /// Applies one `MidiEvent` tagged with `source_bit` (`BIT_MIDI` or `BIT_MOUSE`)
    /// to `engine` and `programs`, suppressing `note_off` while another source still
    /// holds the same note.
    pub fn apply_event<E: SynthEngine + ?Sized>(
        &mut self,
        engine: &mut E,
        programs: &mut ProgramTable,
        event: MidiEvent,
        source_bit: u8,
    ) {
        self.apply_event_with_velocity(
            engine,
            programs,
            event,
            source_bit,
            VelocityConfig::default(),
        );
    }

    /// Applies one tagged `MidiEvent` with an explicit [`VelocityConfig`]
    /// (`Neutral` by default = strict identity; `ADR 0012` Inc. 3).
    pub fn apply_event_with_velocity<E: SynthEngine + ?Sized>(
        &mut self,
        engine: &mut E,
        programs: &mut ProgramTable,
        event: MidiEvent,
        source_bit: u8,
        velocity_cfg: VelocityConfig,
    ) {
        match velocity_cfg.map_message(event.message).normalize() {
            MidiMessage::NoteOn {
                channel,
                note,
                velocity,
            } => {
                self.bits[note.as_usize()] |= source_bit;
                engine.note_on(channel, note, velocity);
            }
            MidiMessage::NoteOff { channel, note, .. } => {
                let idx = note.as_usize();
                self.bits[idx] &= !source_bit;
                if self.bits[idx] == 0 {
                    engine.note_off(channel, note);
                }
            }
            MidiMessage::ControlChange {
                channel,
                controller,
                value,
            } => {
                if matches!(
                    controller,
                    Pedal::CC_ALL_SOUND_OFF | Pedal::CC_ALL_NOTES_OFF
                ) {
                    self.clear();
                }
                engine.control_change(channel, controller, value);
            }
            MidiMessage::ProgramChange { channel, program } => {
                programs.set(channel, program);
                engine.program_change(channel, program);
            }
            MidiMessage::PitchBend { channel, value } => {
                engine.pitch_bend(channel, value);
            }
        }
    }
}

const STEREO_CHANNELS: usize = 2;
#[cfg(feature = "audio-output")]
const DEFAULT_BUFFER_FRAMES: usize = 4096;
const MAX_EVENTS_PER_CALLBACK: usize = 256;

/// Configuration requested when opening an [`AudioOutput`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioOutputConfig {
    /// Preferred output sample rate in Hz (e.g. `48_000` or `44_100`).
    pub preferred_sample_rate: u32,
    /// Optional fixed buffer size in frames (`None` lets the OS pick its low-latency default).
    pub buffer_frames: Option<u32>,
}

impl Default for AudioOutputConfig {
    fn default() -> Self {
        Self {
            preferred_sample_rate: 48_000,
            buffer_frames: None,
        }
    }
}

/// Metadata describing an active audio output stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioDeviceInfo {
    pub name: String,
    pub sample_rate: u32,
    pub channels: u16,
}

/// Errors produced when opening or managing an [`AudioOutput`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AudioOutputError {
    NoDefaultDevice,
    UnsupportedFormat(String),
    StreamBuild(String),
    StreamPlay(String),
    ReaperUnavailable,
}

impl fmt::Display for AudioOutputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDefaultDevice => write!(f, "no default audio output device available"),
            Self::UnsupportedFormat(msg) => write!(f, "unsupported audio format: {msg}"),
            Self::StreamBuild(msg) => write!(f, "failed to build audio output stream: {msg}"),
            Self::StreamPlay(msg) => write!(f, "failed to start audio output stream: {msg}"),
            Self::ReaperUnavailable => write!(f, "audio engine swap channel unavailable"),
        }
    }
}

impl std::error::Error for AudioOutputError {}

/// Real-time stereo audio output driver (`ADR 0011` R06.3).
pub trait AudioOutput {
    /// Device and negotiated stream format metadata.
    fn device_info(&self) -> &AudioDeviceInfo;

    /// Whether the underlying stream is currently active.
    fn is_running(&self) -> bool;

    /// Queues a replacement [`SynthEngine`] to be picked up lock-free by the
    /// audio callback; the replaced engine is dropped off the RT thread.
    fn swap_engine(&self, next: Box<dyn SynthEngine>) -> Result<(), AudioOutputError>;
}

/// Renders `frames` of interleaved stereo `f32` audio from `consumer` + `engine`
/// with zero heap allocations.
pub fn render_stereo_callback(
    consumer: &SpscConsumer,
    engine: &mut dyn SynthEngine,
    programs: &mut ProgramTable,
    out_interleaved: &mut [f32],
    frames: usize,
) {
    let required = frames.saturating_mul(STEREO_CHANNELS);
    if out_interleaved.len() < required {
        out_interleaved.fill(0.0);
        return;
    }

    let outcome = pump_with_programs(consumer, engine, programs, MAX_EVENTS_PER_CALLBACK);
    let _ = outcome;
    engine.render(&mut out_interleaved[..required], frames);
}

/// Renders `frames` of interleaved stereo `f32` audio with wait-free, zero-alloc
/// baseline telemetry (`ADR 0012` Increment 1).
pub fn render_stereo_callback_instrumented(
    consumer: &SpscConsumer,
    engine: &mut dyn SynthEngine,
    programs: &mut ProgramTable,
    out_interleaved: &mut [f32],
    frames: usize,
    telemetry: &AudioTelemetry,
) {
    let start_ts = telemetry.now_us();
    let required = frames.saturating_mul(STEREO_CHANNELS);
    if out_interleaved.len() < required {
        out_interleaved.fill(0.0);
        let dur_us = telemetry.now_us().saturating_sub(start_ts);
        let ring = consumer.stats();
        telemetry.record_callback(
            frames,
            dur_us,
            start_ts.as_micros(),
            ring.dropped,
            ring.lost,
            false,
        );
        return;
    }

    let outcome = pump_with_programs_and_observer(
        consumer,
        engine,
        programs,
        MAX_EVENTS_PER_CALLBACK,
        &mut |event| {
            telemetry.record_midi_event_latency(event.timestamp_us, start_ts);
        },
    );
    engine.render(&mut out_interleaved[..required], frames);

    let dur_us = telemetry.now_us().saturating_sub(start_ts);
    let ring = consumer.stats();
    let recovered = matches!(outcome, PumpOutcome::Recovered(..));
    telemetry.record_callback(
        frames,
        dur_us,
        start_ts.as_micros(),
        ring.dropped,
        ring.lost,
        recovered,
    );
}

fn pump_tagged_ring(
    consumer: &SpscConsumer,
    engine: &mut dyn SynthEngine,
    programs: &mut ProgramTable,
    mask: &mut NoteSourceMask,
    source_bit: u8,
    velocity_cfg: VelocityConfig,
    telemetry: Option<(&AudioTelemetry, rp_core::TimestampUs)>,
) -> bool {
    let mut recovered = false;
    consumer.drain_limited(MAX_EVENTS_PER_CALLBACK, &mut |event| {
        if let Some((tel, start_ts)) = telemetry {
            tel.record_midi_event_latency(event.timestamp_us, start_ts);
        }
        mask.apply_event_with_velocity(engine, programs, event, source_bit, velocity_cfg);
    });
    if consumer.lost() > 0 {
        let _ = recover_all(consumer, engine);
        mask.clear();
        programs.restore(engine);
        recovered = true;
    }
    recovered
}

/// Renders `frames` of interleaved stereo `f32` audio from dual SPSC rings
/// (`midi_consumer` + `ui_consumer`) sharing one channel via [`NoteSourceMask`]
/// (`BIT_MIDI | BIT_MOUSE`), with optional wait-free [`AudioTelemetry`] (`ADR 0012` Inc. 2).
/// Zero heap allocations.
#[allow(clippy::too_many_arguments)]
pub fn render_stereo_callback_dual(
    midi_consumer: &SpscConsumer,
    ui_consumer: &SpscConsumer,
    engine: &mut dyn SynthEngine,
    programs: &mut ProgramTable,
    mask: &mut NoteSourceMask,
    out_interleaved: &mut [f32],
    frames: usize,
    telemetry: Option<&AudioTelemetry>,
) {
    render_stereo_callback_dual_processed(
        midi_consumer,
        ui_consumer,
        engine,
        programs,
        mask,
        out_interleaved,
        frames,
        None,
        None,
        telemetry,
    );
}

/// Dual-SPSC stereo callback with optional per-sample smoothed [`MasterGainProcessor`]
/// and wait-free [`SharedVelocityConfig`] (`ADR 0012` Inc. 3). Zero heap allocations.
#[allow(clippy::too_many_arguments)]
pub fn render_stereo_callback_dual_processed(
    midi_consumer: &SpscConsumer,
    ui_consumer: &SpscConsumer,
    engine: &mut dyn SynthEngine,
    programs: &mut ProgramTable,
    mask: &mut NoteSourceMask,
    out_interleaved: &mut [f32],
    frames: usize,
    gain: Option<&mut MasterGainProcessor>,
    velocity_cfg: Option<&SharedVelocityConfig>,
    telemetry: Option<&AudioTelemetry>,
) {
    let start_ts = telemetry.map(AudioTelemetry::now_us);
    let required = frames.saturating_mul(STEREO_CHANNELS);
    if out_interleaved.len() < required {
        out_interleaved.fill(0.0);
        if let (Some(tel), Some(st)) = (telemetry, start_ts) {
            let dur_us = tel.now_us().saturating_sub(st);
            let m = midi_consumer.stats();
            let u = ui_consumer.stats();
            tel.record_callback(
                frames,
                dur_us,
                st.as_micros(),
                m.dropped.saturating_add(u.dropped),
                m.lost.saturating_add(u.lost),
                false,
            );
        }
        return;
    }

    let vel_snapshot =
        velocity_cfg.map_or_else(VelocityConfig::default, SharedVelocityConfig::load);
    let tel_pair = telemetry.zip(start_ts);
    let rec_midi = pump_tagged_ring(
        midi_consumer,
        engine,
        programs,
        mask,
        BIT_MIDI,
        vel_snapshot,
        tel_pair,
    );
    let rec_ui = pump_tagged_ring(
        ui_consumer,
        engine,
        programs,
        mask,
        BIT_MOUSE,
        vel_snapshot,
        tel_pair,
    );
    engine.render(&mut out_interleaved[..required], frames);
    if let Some(gain_proc) = gain {
        gain_proc.process_interleaved_stereo(&mut out_interleaved[..required], frames);
    }

    if let (Some(tel), Some(st)) = (telemetry, start_ts) {
        let dur_us = tel.now_us().saturating_sub(st);
        let m = midi_consumer.stats();
        let u = ui_consumer.stats();
        tel.record_callback(
            frames,
            dur_us,
            st.as_micros(),
            m.dropped.saturating_add(u.dropped),
            m.lost.saturating_add(u.lost),
            rec_midi || rec_ui,
        );
    }
}

/// Renders an arbitrary device channel count buffer using sub-blocking when
/// `frames > stereo_scratch.len() / 2`, eliminating silent truncation on
/// oversized non-stereo buffers (`ADR 0012` Inc. 2). Zero heap allocations.
#[allow(clippy::too_many_arguments)]
pub fn render_device_buffer_dual(
    midi_consumer: &SpscConsumer,
    ui_consumer: &SpscConsumer,
    engine: &mut dyn SynthEngine,
    programs: &mut ProgramTable,
    mask: &mut NoteSourceMask,
    stereo_scratch: &mut [f32],
    device_out: &mut [f32],
    frames: usize,
    device_channels: usize,
    telemetry: Option<&AudioTelemetry>,
) {
    render_device_buffer_dual_processed(
        midi_consumer,
        ui_consumer,
        engine,
        programs,
        mask,
        stereo_scratch,
        device_out,
        frames,
        device_channels,
        None,
        None,
        telemetry,
    );
}

/// Multichannel sub-blocking dual-SPSC callback with optional [`MasterGainProcessor`]
/// and [`SharedVelocityConfig`] (`ADR 0012` Inc. 3). Zero heap allocations.
#[allow(clippy::too_many_arguments)]
pub fn render_device_buffer_dual_processed(
    midi_consumer: &SpscConsumer,
    ui_consumer: &SpscConsumer,
    engine: &mut dyn SynthEngine,
    programs: &mut ProgramTable,
    mask: &mut NoteSourceMask,
    stereo_scratch: &mut [f32],
    device_out: &mut [f32],
    frames: usize,
    device_channels: usize,
    mut gain: Option<&mut MasterGainProcessor>,
    velocity_cfg: Option<&SharedVelocityConfig>,
    telemetry: Option<&AudioTelemetry>,
) {
    if device_channels == 0 || frames == 0 {
        device_out.fill(0.0);
        return;
    }
    if device_channels == STEREO_CHANNELS {
        render_stereo_callback_dual_processed(
            midi_consumer,
            ui_consumer,
            engine,
            programs,
            mask,
            device_out,
            frames,
            gain,
            velocity_cfg,
            telemetry,
        );
        return;
    }

    let vel_snapshot =
        velocity_cfg.map_or_else(VelocityConfig::default, SharedVelocityConfig::load);
    let start_ts = telemetry.map(AudioTelemetry::now_us);
    let tel_pair = telemetry.zip(start_ts);
    let rec_midi = pump_tagged_ring(
        midi_consumer,
        engine,
        programs,
        mask,
        BIT_MIDI,
        vel_snapshot,
        tel_pair,
    );
    let rec_ui = pump_tagged_ring(
        ui_consumer,
        engine,
        programs,
        mask,
        BIT_MOUSE,
        vel_snapshot,
        tel_pair,
    );

    let max_chunk = (stereo_scratch.len() / STEREO_CHANNELS).max(1);
    let mut offset = 0;
    while offset < frames {
        let chunk = (frames - offset).min(max_chunk);
        let stereo_len = chunk * STEREO_CHANNELS;
        engine.render(&mut stereo_scratch[..stereo_len], chunk);
        if let Some(ref mut gain_proc) = gain {
            gain_proc.process_interleaved_stereo(&mut stereo_scratch[..stereo_len], chunk);
        }
        let dst_start = offset * device_channels;
        let dst_end = (dst_start + chunk * device_channels).min(device_out.len());
        write_interleaved_channels(
            &stereo_scratch[..stereo_len],
            &mut device_out[dst_start..dst_end],
            chunk,
            device_channels,
        );
        offset += chunk;
    }

    if let (Some(tel), Some(st)) = (telemetry, start_ts) {
        let dur_us = tel.now_us().saturating_sub(st);
        let m = midi_consumer.stats();
        let u = ui_consumer.stats();
        tel.record_callback(
            frames,
            dur_us,
            st.as_micros(),
            m.dropped.saturating_add(u.dropped),
            m.lost.saturating_add(u.lost),
            rec_midi || rec_ui,
        );
    }
}

/// Adapts interleaved stereo `f32` samples into an arbitrary device channel count
/// without allocating (pre-sized `stereo_scratch` must hold `frames * 2`).
pub fn write_interleaved_channels(
    stereo_src: &[f32],
    device_out: &mut [f32],
    frames: usize,
    device_channels: usize,
) {
    if device_channels == 0 || frames == 0 {
        device_out.fill(0.0);
        return;
    }
    if device_channels == STEREO_CHANNELS {
        let len = frames.saturating_mul(STEREO_CHANNELS).min(device_out.len());
        device_out[..len].copy_from_slice(&stereo_src[..len]);
        return;
    }

    for frame_idx in 0..frames {
        let src_base = frame_idx * STEREO_CHANNELS;
        let dst_base = frame_idx * device_channels;
        if src_base + 1 >= stereo_src.len() || dst_base + device_channels > device_out.len() {
            break;
        }
        let left = stereo_src[src_base];
        let right = stereo_src[src_base + 1];
        if device_channels == 1 {
            device_out[dst_base] = 0.5 * (left + right);
        } else {
            device_out[dst_base] = left;
            device_out[dst_base + 1] = right;
            for ch in 2..device_channels {
                device_out[dst_base + ch] = 0.0;
            }
        }
    }
}

/// Deterministic headless [`AudioOutput`] for CI, tests, and `--no-audio` runs.
pub struct NullAudioOutput {
    info: AudioDeviceInfo,
    running: AtomicBool,
    consumer: SpscConsumer,
    ui_consumer: Option<SpscConsumer>,
    engine: Mutex<Box<dyn SynthEngine>>,
    programs: Mutex<ProgramTable>,
    mask: Mutex<NoteSourceMask>,
}

impl NullAudioOutput {
    #[must_use]
    pub fn new(consumer: SpscConsumer, engine: Box<dyn SynthEngine>) -> Self {
        let sample_rate = engine.sample_rate();
        Self {
            info: AudioDeviceInfo {
                name: "NullAudioOutput (headless)".to_string(),
                sample_rate,
                channels: 2,
            },
            running: AtomicBool::new(true),
            consumer,
            ui_consumer: None,
            engine: Mutex::new(engine),
            programs: Mutex::new(ProgramTable::new()),
            mask: Mutex::new(NoteSourceMask::new()),
        }
    }

    /// Creates a headless [`NullAudioOutput`] retaining both real SPSC consumers
    /// (`midi` + `ui`) so fallback paths never drop or close the live rings (`ADR 0012` Inc. 2).
    #[must_use]
    pub fn new_dual(
        midi_consumer: SpscConsumer,
        ui_consumer: SpscConsumer,
        engine: Box<dyn SynthEngine>,
    ) -> Self {
        let sample_rate = engine.sample_rate();
        Self {
            info: AudioDeviceInfo {
                name: "NullAudioOutput (headless)".to_string(),
                sample_rate,
                channels: 2,
            },
            running: AtomicBool::new(true),
            consumer: midi_consumer,
            ui_consumer: Some(ui_consumer),
            engine: Mutex::new(engine),
            programs: Mutex::new(ProgramTable::new()),
            mask: Mutex::new(NoteSourceMask::new()),
        }
    }

    /// Manually pumps one audio block in headless tests (`out.len() == frames * 2`).
    pub fn render_block(&self, out_interleaved: &mut [f32], frames: usize) {
        if let (Ok(mut engine), Ok(mut programs), Ok(mut mask)) =
            (self.engine.lock(), self.programs.lock(), self.mask.lock())
        {
            if let Some(ref ui_consumer) = self.ui_consumer {
                render_stereo_callback_dual(
                    &self.consumer,
                    ui_consumer,
                    engine.as_mut(),
                    &mut programs,
                    &mut mask,
                    out_interleaved,
                    frames,
                    None,
                );
            } else {
                render_stereo_callback(
                    &self.consumer,
                    engine.as_mut(),
                    &mut programs,
                    out_interleaved,
                    frames,
                );
            }
        } else {
            out_interleaved.fill(0.0);
        }
    }
}

impl AudioOutput for NullAudioOutput {
    fn device_info(&self) -> &AudioDeviceInfo {
        &self.info
    }

    fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    fn swap_engine(&self, next: Box<dyn SynthEngine>) -> Result<(), AudioOutputError> {
        let mut guard = self
            .engine
            .lock()
            .map_err(|_| AudioOutputError::ReaperUnavailable)?;
        let old = std::mem::replace(&mut *guard, next);
        drop(guard);
        drop(old);
        Ok(())
    }
}

/// Non-blocking engine handoff slots used by the RT callback so old engines
/// (`RustySynthEngine` / `Arc<SoundFont>`) are dropped on a background reaper
/// thread rather than on the OS audio callback (`ADR 0011` item 1.3, `ADR 0012` item 6).
///
/// Uses an `AtomicBool` fast-path (`has_pending`) to avoid touching any mutex in
/// steady state. Because `Mutex::try_lock` is still used when a swap is pending,
/// this path is explicitly documented as **non-blocking** (not strictly lock-free).
pub struct EngineSwapSlots {
    has_pending: AtomicBool,
    pending_next: Mutex<Option<Box<dyn SynthEngine>>>,
    retired: Mutex<Option<Box<dyn SynthEngine>>>,
}

impl EngineSwapSlots {
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            has_pending: AtomicBool::new(false),
            pending_next: Mutex::new(None),
            retired: Mutex::new(None),
        })
    }

    /// Stages a new engine from a non-RT thread.
    pub fn stage_next(&self, next: Box<dyn SynthEngine>) -> Result<(), AudioOutputError> {
        let mut guard = self
            .pending_next
            .lock()
            .map_err(|_| AudioOutputError::ReaperUnavailable)?;
        let stale = guard.replace(next);
        self.has_pending.store(true, Ordering::Release);
        drop(guard);
        drop(stale);
        Ok(())
    }

    /// Non-blocking RT poll: checks `has_pending` atomically first (zero mutex
    /// access in steady state), and swaps in a staged engine only if both
    /// `try_lock`s succeed and `retired` is empty (never blocks, never drops on RT).
    pub fn try_swap_on_rt(&self, current: &mut Box<dyn SynthEngine>) -> bool {
        if !self.has_pending.load(Ordering::Acquire) {
            return false;
        }
        let Ok(mut next_guard) = self.pending_next.try_lock() else {
            return false;
        };
        if next_guard.is_none() {
            self.has_pending.store(false, Ordering::Release);
            return false;
        }
        let Ok(mut retired_guard) = self.retired.try_lock() else {
            return false;
        };
        if retired_guard.is_some() {
            return false;
        }
        if let Some(next) = next_guard.take() {
            let old = std::mem::replace(current, next);
            *retired_guard = Some(old);
            self.has_pending.store(false, Ordering::Release);
            return true;
        }
        false
    }

    /// Reclaims and drops any retired engine from the background reaper thread.
    pub fn reap_retired(&self) -> bool {
        let retired = if let Ok(mut guard) = self.retired.lock() {
            guard.take()
        } else {
            None
        };
        let reaped = retired.is_some();
        drop(retired);
        reaped
    }
}

#[cfg(feature = "audio-output")]
mod cpal_backend {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;
    use std::thread::{self, JoinHandle};
    use std::time::Duration;

    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{BufferSize, SampleFormat, Stream, StreamConfig};
    use rp_midi::spsc::SpscConsumer;

    use super::{
        AudioDeviceInfo, AudioOutput, AudioOutputConfig, AudioOutputError, DEFAULT_BUFFER_FRAMES,
        EngineSwapSlots, MasterGainProcessor, NoteSourceMask, STEREO_CHANNELS,
        SharedVelocityConfig, render_device_buffer_dual_processed, render_stereo_callback,
        render_stereo_callback_instrumented, write_interleaved_channels,
    };
    use crate::engine::SynthEngine;
    use crate::gain::MasterGainControl;
    use crate::recovery::ProgramTable;
    use crate::telemetry::AudioTelemetry;

    /// Cross-platform audio output powered by `cpal` (WASAPI / CoreAudio / ALSA)
    /// without `asio`/`jack`/`pipewire`/`pulseaudio` (`ADR 0011` R06.3).
    pub struct CpalAudioOutput {
        info: AudioDeviceInfo,
        running: Arc<AtomicBool>,
        swap_slots: Arc<EngineSwapSlots>,
        telemetry: Option<Arc<AudioTelemetry>>,
        reaper_stop: Arc<AtomicBool>,
        reaper_tx: Option<mpsc::SyncSender<()>>,
        reaper_thread: Option<JoinHandle<()>>,
        _stream: Stream,
    }

    impl CpalAudioOutput {
        pub fn open_default(
            consumer: SpscConsumer,
            initial_engine: Box<dyn SynthEngine>,
            config: AudioOutputConfig,
        ) -> Result<Self, AudioOutputError> {
            Self::open_default_inner(consumer, initial_engine, config, None)
        }

        /// Opens the default OS audio output with wait-free baseline telemetry
        /// attached to the RT callback and error callback (`ADR 0012` Inc. 1).
        /// Does not alter WASAPI/ALSA/CoreAudio buffer configuration or behavior.
        pub fn open_default_with_telemetry(
            consumer: SpscConsumer,
            initial_engine: Box<dyn SynthEngine>,
            config: AudioOutputConfig,
            telemetry: Arc<AudioTelemetry>,
        ) -> Result<Self, AudioOutputError> {
            Self::open_default_inner(consumer, initial_engine, config, Some(telemetry))
        }

        /// Opens the default OS audio output with dual SPSC rings (`midi` + `ui`)
        /// merged via [`NoteSourceMask`] and multichannel sub-blocking (`ADR 0012` Inc. 2).
        ///
        /// On failure, returns `(AudioOutputError, midi_consumer, ui_consumer)` so
        /// the caller can fall back to [`NullAudioOutput::new_dual`] without losing
        /// the live ring consumers.
        pub fn open_default_dual(
            midi_consumer: SpscConsumer,
            ui_consumer: SpscConsumer,
            initial_engine: Box<dyn SynthEngine>,
            config: AudioOutputConfig,
            telemetry: Option<Arc<AudioTelemetry>>,
        ) -> Result<Self, (AudioOutputError, SpscConsumer, SpscConsumer)> {
            Self::open_default_dual_with_controls(
                midi_consumer,
                ui_consumer,
                initial_engine,
                config,
                None,
                None,
                telemetry,
            )
        }

        /// Opens the default OS audio output with dual SPSC rings, per-sample
        /// smoothed [`MasterGainControl`], synchronized [`SharedVelocityConfig`],
        /// and wait-free [`AudioTelemetry`] (`ADR 0012` Inc. 3).
        #[allow(clippy::too_many_arguments)]
        pub fn open_default_dual_with_controls(
            midi_consumer: SpscConsumer,
            ui_consumer: SpscConsumer,
            initial_engine: Box<dyn SynthEngine>,
            config: AudioOutputConfig,
            gain_control: Option<Arc<MasterGainControl>>,
            velocity_config: Option<Arc<SharedVelocityConfig>>,
            telemetry: Option<Arc<AudioTelemetry>>,
        ) -> Result<Self, (AudioOutputError, SpscConsumer, SpscConsumer)> {
            let host = cpal::default_host();
            let Some(device) = host.default_output_device() else {
                return Err((
                    AudioOutputError::NoDefaultDevice,
                    midi_consumer,
                    ui_consumer,
                ));
            };

            let name = device
                .description()
                .map(|d| d.name().to_string())
                .unwrap_or_else(|_| "Default Output Device".to_string());

            let default_cfg = match device.default_output_config() {
                Ok(cfg) => cfg,
                Err(err) => {
                    return Err((
                        AudioOutputError::UnsupportedFormat(err.to_string()),
                        midi_consumer,
                        ui_consumer,
                    ));
                }
            };

            if default_cfg.sample_format() != SampleFormat::F32 {
                return Err((
                    AudioOutputError::UnsupportedFormat(format!(
                        "expected f32 output format, got {:?}",
                        default_cfg.sample_format()
                    )),
                    midi_consumer,
                    ui_consumer,
                ));
            }

            let negotiated_sr = choose_sample_rate(&device, config.preferred_sample_rate)
                .unwrap_or(default_cfg.sample_rate());
            let channels = default_cfg.channels().max(1);

            let stream_config = StreamConfig {
                channels,
                sample_rate: negotiated_sr,
                buffer_size: config
                    .buffer_frames
                    .map_or(BufferSize::Default, BufferSize::Fixed),
            };

            let info = AudioDeviceInfo {
                name,
                sample_rate: negotiated_sr,
                channels,
            };
            if let Some(ref tel) = telemetry {
                tel.set_stream_format(negotiated_sr, channels);
            }
            let telemetry_rt = telemetry.clone();
            let telemetry_err = telemetry.clone();

            let running = Arc::new(AtomicBool::new(true));
            let running_err = Arc::clone(&running);
            let swap_slots = EngineSwapSlots::new();
            let swap_rt = Arc::clone(&swap_slots);
            let swap_reaper = Arc::clone(&swap_slots);

            let reaper_stop = Arc::new(AtomicBool::new(false));
            let reaper_stop_bg = Arc::clone(&reaper_stop);
            let (reaper_tx, reaper_rx) = mpsc::sync_channel::<()>(4);
            let reaper_notify = reaper_tx.clone();

            let reaper_thread = match thread::Builder::new()
                .name("rp-audio-reaper".to_string())
                .spawn(move || {
                    while !reaper_stop_bg.load(Ordering::Acquire) {
                        let _ = reaper_rx.recv_timeout(Duration::from_millis(50));
                        swap_reaper.reap_retired();
                    }
                    swap_reaper.reap_retired();
                }) {
                Ok(handle) => handle,
                Err(err) => {
                    return Err((
                        AudioOutputError::StreamBuild(err.to_string()),
                        midi_consumer,
                        ui_consumer,
                    ));
                }
            };

            let mut engine = initial_engine;
            let mut programs = ProgramTable::new();
            let mut mask = NoteSourceMask::new();
            let mut gain_proc =
                gain_control.map(|ctrl| MasterGainProcessor::new(ctrl, negotiated_sr));
            let mut stereo_scratch = vec![0.0_f32; DEFAULT_BUFFER_FRAMES * STEREO_CHANNELS];
            let device_channels = usize::from(channels);

            struct ConsumerReturnGuard {
                consumer: Option<SpscConsumer>,
                slot: Arc<std::sync::Mutex<Option<SpscConsumer>>>,
            }
            impl Drop for ConsumerReturnGuard {
                fn drop(&mut self) {
                    if let (Some(c), Ok(mut g)) = (self.consumer.take(), self.slot.lock()) {
                        *g = Some(c);
                    }
                }
            }

            let midi_slot = Arc::new(std::sync::Mutex::new(None));
            let ui_slot = Arc::new(std::sync::Mutex::new(None));
            let midi_guard = ConsumerReturnGuard {
                consumer: Some(midi_consumer),
                slot: Arc::clone(&midi_slot),
            };
            let ui_guard = ConsumerReturnGuard {
                consumer: Some(ui_consumer),
                slot: Arc::clone(&ui_slot),
            };

            let stream = match device.build_output_stream(
                &stream_config,
                move |data: &mut [f32], _info: &cpal::OutputCallbackInfo| {
                    if swap_rt.try_swap_on_rt(&mut engine) {
                        let _ = reaper_notify.try_send(());
                    }
                    let (Some(mc), Some(uc)) =
                        (midi_guard.consumer.as_ref(), ui_guard.consumer.as_ref())
                    else {
                        data.fill(0.0);
                        return;
                    };
                    let frames = data.len() / device_channels;
                    render_device_buffer_dual_processed(
                        mc,
                        uc,
                        engine.as_mut(),
                        &mut programs,
                        &mut mask,
                        &mut stereo_scratch,
                        data,
                        frames,
                        device_channels,
                        gain_proc.as_mut(),
                        velocity_config.as_deref(),
                        telemetry_rt.as_deref(),
                    );
                },
                move |err| {
                    if let Some(ref tel) = telemetry_err {
                        if matches!(err, cpal::StreamError::BufferUnderrun) {
                            tel.record_backend_underrun();
                        }
                        tel.record_stream_error();
                    }
                    running_err.store(false, Ordering::Release);
                    eprintln!("cpal audio stream error: {err}");
                },
                None,
            ) {
                Ok(stream) => stream,
                Err(err) => {
                    reaper_stop.store(true, Ordering::Release);
                    let _ = reaper_tx.try_send(());
                    let _ = reaper_thread.join();
                    let mc = midi_slot
                        .lock()
                        .ok()
                        .and_then(|mut g| g.take())
                        .expect("midi consumer returned on build failure");
                    let uc = ui_slot
                        .lock()
                        .ok()
                        .and_then(|mut g| g.take())
                        .expect("ui consumer returned on build failure");
                    return Err((AudioOutputError::StreamBuild(err.to_string()), mc, uc));
                }
            };

            if let Err(err) = stream.play() {
                drop(stream);
                reaper_stop.store(true, Ordering::Release);
                let _ = reaper_tx.try_send(());
                let _ = reaper_thread.join();
                let mc = midi_slot
                    .lock()
                    .ok()
                    .and_then(|mut g| g.take())
                    .expect("midi consumer returned on play failure");
                let uc = ui_slot
                    .lock()
                    .ok()
                    .and_then(|mut g| g.take())
                    .expect("ui consumer returned on play failure");
                return Err((AudioOutputError::StreamPlay(err.to_string()), mc, uc));
            }

            Ok(Self {
                info,
                running,
                swap_slots,
                telemetry,
                reaper_stop,
                reaper_tx: Some(reaper_tx),
                reaper_thread: Some(reaper_thread),
                _stream: stream,
            })
        }

        #[must_use]
        pub fn telemetry(&self) -> Option<&Arc<AudioTelemetry>> {
            self.telemetry.as_ref()
        }

        fn open_default_inner(
            consumer: SpscConsumer,
            initial_engine: Box<dyn SynthEngine>,
            config: AudioOutputConfig,
            telemetry: Option<Arc<AudioTelemetry>>,
        ) -> Result<Self, AudioOutputError> {
            let host = cpal::default_host();
            let device = host
                .default_output_device()
                .ok_or(AudioOutputError::NoDefaultDevice)?;

            let name = device
                .description()
                .map(|d| d.name().to_string())
                .unwrap_or_else(|_| "Default Output Device".to_string());

            let default_cfg = device
                .default_output_config()
                .map_err(|err| AudioOutputError::UnsupportedFormat(err.to_string()))?;

            if default_cfg.sample_format() != SampleFormat::F32 {
                return Err(AudioOutputError::UnsupportedFormat(format!(
                    "expected f32 output format, got {:?}",
                    default_cfg.sample_format()
                )));
            }

            let negotiated_sr = choose_sample_rate(&device, config.preferred_sample_rate)
                .unwrap_or(default_cfg.sample_rate());
            let channels = default_cfg.channels().max(1);

            let stream_config = StreamConfig {
                channels,
                sample_rate: negotiated_sr,
                buffer_size: config
                    .buffer_frames
                    .map_or(BufferSize::Default, BufferSize::Fixed),
            };

            let info = AudioDeviceInfo {
                name,
                sample_rate: negotiated_sr,
                channels,
            };
            if let Some(ref tel) = telemetry {
                tel.set_stream_format(negotiated_sr, channels);
            }
            let telemetry_rt = telemetry.clone();
            let telemetry_err = telemetry.clone();

            let running = Arc::new(AtomicBool::new(true));
            let running_err = Arc::clone(&running);
            let swap_slots = EngineSwapSlots::new();
            let swap_rt = Arc::clone(&swap_slots);
            let swap_reaper = Arc::clone(&swap_slots);

            let reaper_stop = Arc::new(AtomicBool::new(false));
            let reaper_stop_bg = Arc::clone(&reaper_stop);
            let (reaper_tx, reaper_rx) = mpsc::sync_channel::<()>(4);
            let reaper_notify = reaper_tx.clone();

            let reaper_thread = thread::Builder::new()
                .name("rp-audio-reaper".to_string())
                .spawn(move || {
                    while !reaper_stop_bg.load(Ordering::Acquire) {
                        let _ = reaper_rx.recv_timeout(Duration::from_millis(50));
                        swap_reaper.reap_retired();
                    }
                    swap_reaper.reap_retired();
                })
                .map_err(|err| AudioOutputError::StreamBuild(err.to_string()))?;

            let mut engine = initial_engine;
            let mut programs = ProgramTable::new();
            let mut stereo_scratch = vec![0.0_f32; DEFAULT_BUFFER_FRAMES * STEREO_CHANNELS];
            let device_channels = usize::from(channels);

            let stream = device
                .build_output_stream(
                    &stream_config,
                    move |data: &mut [f32], _info: &cpal::OutputCallbackInfo| {
                        if swap_rt.try_swap_on_rt(&mut engine) {
                            let _ = reaper_notify.try_send(());
                        }
                        let frames = data.len() / device_channels;
                        if device_channels == STEREO_CHANNELS {
                            if let Some(ref tel) = telemetry_rt {
                                render_stereo_callback_instrumented(
                                    &consumer,
                                    engine.as_mut(),
                                    &mut programs,
                                    data,
                                    frames,
                                    tel,
                                );
                            } else {
                                render_stereo_callback(
                                    &consumer,
                                    engine.as_mut(),
                                    &mut programs,
                                    data,
                                    frames,
                                );
                            }
                        } else {
                            let max_frames = (stereo_scratch.len() / STEREO_CHANNELS).max(1);
                            let mut offset = 0;
                            while offset < frames {
                                let chunk = (frames - offset).min(max_frames);
                                let stereo_len = chunk * STEREO_CHANNELS;
                                if offset == 0 {
                                    if let Some(ref tel) = telemetry_rt {
                                        render_stereo_callback_instrumented(
                                            &consumer,
                                            engine.as_mut(),
                                            &mut programs,
                                            &mut stereo_scratch[..stereo_len],
                                            chunk,
                                            tel,
                                        );
                                    } else {
                                        render_stereo_callback(
                                            &consumer,
                                            engine.as_mut(),
                                            &mut programs,
                                            &mut stereo_scratch[..stereo_len],
                                            chunk,
                                        );
                                    }
                                } else {
                                    engine.render(&mut stereo_scratch[..stereo_len], chunk);
                                }
                                let dst_start = offset * device_channels;
                                let dst_end = (dst_start + chunk * device_channels).min(data.len());
                                write_interleaved_channels(
                                    &stereo_scratch[..stereo_len],
                                    &mut data[dst_start..dst_end],
                                    chunk,
                                    device_channels,
                                );
                                offset += chunk;
                            }
                        }
                    },
                    move |err| {
                        if let Some(ref tel) = telemetry_err {
                            if matches!(err, cpal::StreamError::BufferUnderrun) {
                                tel.record_backend_underrun();
                            }
                            tel.record_stream_error();
                        }
                        running_err.store(false, Ordering::Release);
                        eprintln!("cpal audio stream error: {err}");
                    },
                    None,
                )
                .map_err(|err| AudioOutputError::StreamBuild(err.to_string()))?;

            stream
                .play()
                .map_err(|err| AudioOutputError::StreamPlay(err.to_string()))?;

            Ok(Self {
                info,
                running,
                swap_slots,
                telemetry,
                reaper_stop,
                reaper_tx: Some(reaper_tx),
                reaper_thread: Some(reaper_thread),
                _stream: stream,
            })
        }
    }

    impl AudioOutput for CpalAudioOutput {
        fn device_info(&self) -> &AudioDeviceInfo {
            &self.info
        }

        fn is_running(&self) -> bool {
            self.running.load(Ordering::Acquire)
        }

        fn swap_engine(&self, next: Box<dyn SynthEngine>) -> Result<(), AudioOutputError> {
            self.swap_slots.stage_next(next)
        }
    }

    impl Drop for CpalAudioOutput {
        fn drop(&mut self) {
            self.reaper_stop.store(true, Ordering::Release);
            if let Some(tx) = self.reaper_tx.take() {
                let _ = tx.try_send(());
            }
            if let Some(handle) = self.reaper_thread.take() {
                let _ = handle.join();
            }
        }
    }

    fn choose_sample_rate(device: &cpal::Device, preferred: u32) -> Option<u32> {
        let ranges = device.supported_output_configs().ok()?;
        for range in ranges {
            if range.sample_format() == SampleFormat::F32
                && range.min_sample_rate() <= preferred
                && preferred <= range.max_sample_rate()
            {
                return Some(preferred);
            }
        }
        None
    }
}

#[cfg(feature = "audio-output")]
pub use cpal_backend::CpalAudioOutput;

#[cfg(test)]
mod tests {
    use rp_core::{
        Channel, Clock, FakeClock, MidiEvent, MidiMessage, Note, Program, TimestampUs, Velocity,
    };
    use rp_midi::spsc;

    use super::{
        AudioOutput, BIT_MIDI, BIT_MOUSE, EngineSwapSlots, NoteSourceMask, NullAudioOutput,
        render_device_buffer_dual, render_stereo_callback, write_interleaved_channels,
    };
    use crate::null::NullSynth;
    use crate::recovery::ProgramTable;

    #[test]
    fn null_audio_output_pumps_spsc_and_renders_stereo_interleaved() {
        let clock = FakeClock::new(100);
        let (producer, consumer) = spsc::new(64).expect("valid capacity");
        let output = NullAudioOutput::new(consumer, Box::new(NullSynth::new(48_000)));
        assert!(output.is_running());
        assert_eq!(output.device_info().sample_rate, 48_000);
        assert_eq!(output.device_info().channels, 2);

        let ev = MidiEvent::new(
            clock.now_us(),
            MidiMessage::NoteOn {
                channel: Channel::new(0).unwrap(),
                note: Note::new(60).unwrap(),
                velocity: Velocity::new(100).unwrap(),
            },
        );
        assert!(producer.push(ev).is_ok());

        let mut buf = vec![1.0_f32; 256 * 2];
        output.render_block(&mut buf, 256);
        assert!(buf.iter().all(|&s| s == 0.0));
    }

    #[test]
    fn engine_swap_slots_stage_swap_on_rt_and_reap_off_rt() {
        let slots = EngineSwapSlots::new();
        let mut active: Box<dyn crate::SynthEngine> = Box::new(NullSynth::new(44_100));
        assert!(!slots.try_swap_on_rt(&mut active));

        slots
            .stage_next(Box::new(NullSynth::new(48_000)))
            .expect("stage_next must succeed");
        assert!(slots.try_swap_on_rt(&mut active));
        assert_eq!(active.sample_rate(), 48_000);

        // Second stage while retired slot is still occupied must defer RT swap.
        slots
            .stage_next(Box::new(NullSynth::new(96_000)))
            .expect("stage_next must succeed");
        assert!(!slots.try_swap_on_rt(&mut active));

        // Reaper thread clears retired slot, allowing next RT swap.
        assert!(slots.reap_retired());
        assert!(slots.try_swap_on_rt(&mut active));
        assert_eq!(active.sample_rate(), 96_000);
        assert!(slots.reap_retired());
    }

    #[test]
    fn write_interleaved_channels_handles_mono_and_multichannel() {
        let stereo = [0.2_f32, 0.6, -0.4, 0.8];
        let mut mono = [0.0_f32; 2];
        write_interleaved_channels(&stereo, &mut mono, 2, 1);
        assert!((mono[0] - 0.4).abs() < 1e-6);
        assert!((mono[1] - 0.2).abs() < 1e-6);

        let mut quad = [1.0_f32; 8];
        write_interleaved_channels(&stereo, &mut quad, 2, 4);
        assert_eq!(quad, [0.2, 0.6, 0.0, 0.0, -0.4, 0.8, 0.0, 0.0]);
    }

    #[test]
    fn render_stereo_callback_updates_program_table() {
        let (producer, consumer) = spsc::new(32).expect("valid capacity");
        let mut engine = NullSynth::new(48_000);
        let mut programs = ProgramTable::new();

        let ch0 = Channel::new(0).unwrap();
        let prog = Program::new(40).unwrap();
        assert!(
            producer
                .push(MidiEvent::new(
                    TimestampUs::from_micros(1),
                    MidiMessage::ProgramChange {
                        channel: ch0,
                        program: prog,
                    },
                ))
                .is_ok()
        );

        let mut out = vec![0.0_f32; 64 * 2];
        render_stereo_callback(&consumer, &mut engine, &mut programs, &mut out, 64);
        assert_eq!(programs.get(ch0), prog);
    }

    #[test]
    fn note_source_mask_merges_midi_and_mouse_without_premature_note_off() {
        let mut engine = NullSynth::new(48_000);
        let mut programs = ProgramTable::new();
        let mut mask = NoteSourceMask::new();
        let ch0 = Channel::new(0).unwrap();
        let c4 = Note::new(60).unwrap();
        let v100 = Velocity::new(100).unwrap();

        let on = MidiEvent::new(
            TimestampUs::from_micros(1),
            MidiMessage::NoteOn {
                channel: ch0,
                note: c4,
                velocity: v100,
            },
        );
        let off = MidiEvent::new(
            TimestampUs::from_micros(2),
            MidiMessage::NoteOff {
                channel: ch0,
                note: c4,
                velocity: Velocity::new(0).unwrap(),
            },
        );

        mask.apply_event(&mut engine, &mut programs, on, BIT_MIDI);
        mask.apply_event(&mut engine, &mut programs, on, BIT_MOUSE);
        assert_eq!(mask.bits_for(60), BIT_MIDI | BIT_MOUSE);

        // Releasing mouse while MIDI still holds C4 must NOT send note_off.
        mask.apply_event(&mut engine, &mut programs, off, BIT_MOUSE);
        assert_eq!(mask.bits_for(60), BIT_MIDI);
        assert_eq!(engine.counters().1, 0);

        // Releasing MIDI clears the last bit and sends note_off.
        mask.apply_event(&mut engine, &mut programs, off, BIT_MIDI);
        assert_eq!(mask.bits_for(60), 0);
        assert_eq!(engine.counters().1, 1);
    }

    #[test]
    fn render_device_buffer_dual_sub_blocks_oversized_multichannel_buffers() {
        let (_mp, mc) = spsc::new(16).expect("valid");
        let (_up, uc) = spsc::new(16).expect("valid");
        let mut engine = NullSynth::new(48_000);
        let mut programs = ProgramTable::new();
        let mut mask = NoteSourceMask::new();

        // Scratch holds only 64 stereo frames, but device asks for 200 quad frames.
        let mut scratch = vec![0.0_f32; 64 * 2];
        let mut device_out = vec![1.0_f32; 200 * 4];
        render_device_buffer_dual(
            &mc,
            &uc,
            &mut engine,
            &mut programs,
            &mut mask,
            &mut scratch,
            &mut device_out,
            200,
            4,
            None,
        );
        assert!(
            device_out.iter().all(|&s| s == 0.0),
            "all 200 frames must be rendered via sub-blocking without truncation"
        );
        assert_eq!(engine.counters().3, 200);
    }

    #[cfg(feature = "rustysynth")]
    #[test]
    fn dual_processed_callback_applies_velocity_config_and_smoothed_master_gain() {
        use std::io::Cursor;
        use std::sync::Arc;

        use rp_core::{SharedVelocityConfig, VelocityConfig, VelocityCurve};

        use crate::gain::{MasterGainControl, MasterGainProcessor};
        use crate::rustysynth_backend::{
            RustySynthConfig, RustySynthEngine, build_synthetic_test_sf2,
        };

        let sf_bytes = build_synthetic_test_sf2();
        let sf = Arc::new(
            rustysynth::SoundFont::new(&mut Cursor::new(sf_bytes)).expect("synthetic sf2 loads"),
        );
        let mut engine = RustySynthEngine::from_soundfont(sf, RustySynthConfig::new(48_000))
            .expect("synthesizer builds");
        let (midi_prod, midi_cons) = spsc::new(32).expect("valid");
        let (_ui_prod, ui_cons) = spsc::new(32).expect("valid");
        let mut programs = ProgramTable::new();
        let mut mask = NoteSourceMask::new();

        let gain_ctrl = MasterGainControl::new();
        gain_ctrl.set_gain_db(6.0);
        let mut gain_proc = MasterGainProcessor::new(Arc::clone(&gain_ctrl), 48_000);
        // Opt-in floor lifts soft vel=4 (normally silenced by rustysynth NON_AUDIBLE) to audible vel=32.
        let vel_cfg = SharedVelocityConfig::new(VelocityConfig::new(VelocityCurve::Neutral, 32));

        let ch0 = Channel::new(0).unwrap();
        let c4 = Note::new(60).unwrap();
        midi_prod
            .push(MidiEvent::new(
                TimestampUs::from_micros(10),
                MidiMessage::NoteOn {
                    channel: ch0,
                    note: c4,
                    velocity: Velocity::new(4).unwrap(),
                },
            ))
            .expect("room");

        let mut out = vec![0.0_f32; 512 * 2];
        super::render_stereo_callback_dual_processed(
            &midi_cons,
            &ui_cons,
            &mut engine,
            &mut programs,
            &mut mask,
            &mut out,
            512,
            Some(&mut gain_proc),
            Some(&vel_cfg),
            None,
        );

        let peak = gain_ctrl.take_peak_linear();
        assert!(
            peak > 0.001,
            "opt-in velocity floor + MasterGain must produce audible signal, got peak={peak}"
        );
        assert!(out.iter().all(|s| s.is_finite() && !s.is_subnormal()));
    }
}
