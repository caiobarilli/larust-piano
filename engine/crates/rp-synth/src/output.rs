//! Audio output contract (`ADR 0011` R06.3): `trait AudioOutput`, deterministic
//! headless [`NullAudioOutput`], zero-alloc RT callback pipeline, and optional
//! `cpal` backend (`audio-output` feature) with off-RT engine reaper.

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use rp_midi::spsc::SpscConsumer;

use crate::engine::SynthEngine;
use crate::recovery::{
    ProgramTable, PumpOutcome, pump_with_programs, pump_with_programs_and_observer,
};
use crate::telemetry::AudioTelemetry;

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
    engine: Mutex<Box<dyn SynthEngine>>,
    programs: Mutex<ProgramTable>,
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
            engine: Mutex::new(engine),
            programs: Mutex::new(ProgramTable::new()),
        }
    }

    /// Manually pumps one audio block in headless tests (`out.len() == frames * 2`).
    pub fn render_block(&self, out_interleaved: &mut [f32], frames: usize) {
        if let (Ok(mut engine), Ok(mut programs)) = (self.engine.lock(), self.programs.lock()) {
            render_stereo_callback(
                &self.consumer,
                engine.as_mut(),
                &mut programs,
                out_interleaved,
                frames,
            );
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

/// Lock-free / non-blocking engine handoff slots used by the RT callback so old
/// engines (`RustySynthEngine` / `Arc<SoundFont>`) are dropped on a background
/// reaper thread rather than on the OS audio callback (`ADR 0011` item 1.3).
pub struct EngineSwapSlots {
    pending_next: Mutex<Option<Box<dyn SynthEngine>>>,
    retired: Mutex<Option<Box<dyn SynthEngine>>>,
}

impl EngineSwapSlots {
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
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
        drop(guard);
        drop(stale);
        Ok(())
    }

    /// Non-blocking RT poll: swaps in a staged engine only if both `try_lock`s
    /// succeed and `retired` is empty (never blocks, never drops on RT thread).
    pub fn try_swap_on_rt(&self, current: &mut Box<dyn SynthEngine>) -> bool {
        let Ok(mut next_guard) = self.pending_next.try_lock() else {
            return false;
        };
        if next_guard.is_none() {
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
        EngineSwapSlots, STEREO_CHANNELS, render_stereo_callback,
        render_stereo_callback_instrumented, write_interleaved_channels,
    };
    use crate::engine::SynthEngine;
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
                            let max_frames = stereo_scratch.len() / STEREO_CHANNELS;
                            let safe_frames = frames.min(max_frames);
                            if let Some(ref tel) = telemetry_rt {
                                render_stereo_callback_instrumented(
                                    &consumer,
                                    engine.as_mut(),
                                    &mut programs,
                                    &mut stereo_scratch,
                                    safe_frames,
                                    tel,
                                );
                            } else {
                                render_stereo_callback(
                                    &consumer,
                                    engine.as_mut(),
                                    &mut programs,
                                    &mut stereo_scratch,
                                    safe_frames,
                                );
                            }
                            write_interleaved_channels(
                                &stereo_scratch,
                                data,
                                safe_frames,
                                device_channels,
                            );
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
        AudioOutput, EngineSwapSlots, NullAudioOutput, render_stereo_callback,
        write_interleaved_channels,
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
}
