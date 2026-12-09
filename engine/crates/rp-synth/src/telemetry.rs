//! Wait-free, zero-allocation real-time audio telemetry (`ADR 0012` Increment 1).
//!
//! All RT recording methods use only `AtomicU64` operations (`Relaxed` / `Acquire` /
//! `Release`) and `MonotonicClock::now_us()` — zero heap allocations, zero locks,
//! zero I/O, and 100 % safe Rust (`unsafe_code = "forbid"`).
//!
//! Scope distinction (`ADR 0005` D10 / `ADR 0012`):
//! `midi_to_audio_us` measures **internal software latency** from the MIDI event
//! capture timestamp (`MidirBackend` / loopback clock) through the SPSC ring to
//! consumption at the start of the audio callback. It does **not** include USB/MIDI
//! hardware latency, OS audio mixer/DAC buffer latency, or acoustic propagation.

use std::fmt::Write as _;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use rp_core::{Clock, MonotonicClock, TimestampUs};

const BUCKET_FINE_COUNT: usize = 256; // 0..=255 us (1 us resolution)
const BUCKET_MED_COUNT: usize = 200; // 256..=2255 us (10 us resolution)
const BUCKET_COARSE_COUNT: usize = 200; // 2256..=22255 us (100 us resolution)
const BUCKET_WIDE_COUNT: usize = 200; // 22256..=222255 us (1000 us resolution)
const HISTOGRAM_BUCKETS: usize =
    BUCKET_FINE_COUNT + BUCKET_MED_COUNT + BUCKET_COARSE_COUNT + BUCKET_WIDE_COUNT + 1;

const FINE_END_US: u64 = 256;
const MED_END_US: u64 = FINE_END_US + (BUCKET_MED_COUNT as u64) * 10; // 2_256 us
const COARSE_END_US: u64 = MED_END_US + (BUCKET_COARSE_COUNT as u64) * 100; // 22_256 us
const WIDE_END_US: u64 = COARSE_END_US + (BUCKET_WIDE_COUNT as u64) * 1_000; // 222_256 us

/// Point-in-time snapshot of a [`LatencyHistogram`], computed off the RT thread.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HistogramSnapshot {
    pub count: u64,
    pub min_us: u64,
    pub mean_us: f64,
    pub p50_us: u64,
    pub p99_us: u64,
    pub p99_9_us: u64,
    pub max_us: u64,
}

impl Default for HistogramSnapshot {
    fn default() -> Self {
        Self {
            count: 0,
            min_us: 0,
            mean_us: 0.0,
            p50_us: 0,
            p99_us: 0,
            p99_9_us: 0,
            max_us: 0,
        }
    }
}

/// Fixed-size, wait-free atomic latency histogram in microseconds.
pub struct LatencyHistogram {
    buckets: Box<[AtomicU64]>,
    count: AtomicU64,
    sum_us: AtomicU64,
    min_us: AtomicU64,
    max_us: AtomicU64,
}

impl LatencyHistogram {
    #[must_use]
    pub fn new() -> Self {
        let buckets = (0..HISTOGRAM_BUCKETS)
            .map(|_| AtomicU64::new(0))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Self {
            buckets,
            count: AtomicU64::new(0),
            sum_us: AtomicU64::new(0),
            min_us: AtomicU64::new(u64::MAX),
            max_us: AtomicU64::new(0),
        }
    }

    /// Wait-free O(1) sample recording for RT audio callbacks.
    #[inline]
    pub fn record(&self, value_us: u64) {
        let idx = bucket_index(value_us);
        self.buckets[idx].fetch_add(1, Ordering::Relaxed);
        self.count.fetch_add(1, Ordering::Relaxed);
        self.sum_us.fetch_add(value_us, Ordering::Relaxed);
        self.min_us.fetch_min(value_us, Ordering::Relaxed);
        self.max_us.fetch_max(value_us, Ordering::Relaxed);
    }

    /// Reads an approximate lock-free snapshot (intended for off-RT reporting).
    #[must_use]
    pub fn snapshot(&self) -> HistogramSnapshot {
        let count = self.count.load(Ordering::Relaxed);
        if count == 0 {
            return HistogramSnapshot::default();
        }
        let sum = self.sum_us.load(Ordering::Relaxed);
        let min_us = self.min_us.load(Ordering::Relaxed);
        let max_us = self.max_us.load(Ordering::Relaxed);

        let mut counts = [0_u64; HISTOGRAM_BUCKETS];
        let mut total = 0_u64;
        for (dst, src) in counts.iter_mut().zip(self.buckets.iter()) {
            let c = src.load(Ordering::Relaxed);
            *dst = c;
            total = total.saturating_add(c);
        }
        let denom = total.max(1);
        let mean_us = sum as f64 / count as f64;

        HistogramSnapshot {
            count,
            min_us: if min_us == u64::MAX { 0 } else { min_us },
            mean_us,
            p50_us: percentile_from_buckets(&counts, denom, 0.50, min_us, max_us),
            p99_us: percentile_from_buckets(&counts, denom, 0.99, min_us, max_us),
            p99_9_us: percentile_from_buckets(&counts, denom, 0.999, min_us, max_us),
            max_us,
        }
    }
}

impl Default for LatencyHistogram {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
const fn bucket_index(value_us: u64) -> usize {
    if value_us < FINE_END_US {
        value_us as usize
    } else if value_us < MED_END_US {
        BUCKET_FINE_COUNT + ((value_us - FINE_END_US) / 10) as usize
    } else if value_us < COARSE_END_US {
        BUCKET_FINE_COUNT + BUCKET_MED_COUNT + ((value_us - MED_END_US) / 100) as usize
    } else if value_us < WIDE_END_US {
        BUCKET_FINE_COUNT
            + BUCKET_MED_COUNT
            + BUCKET_COARSE_COUNT
            + ((value_us - COARSE_END_US) / 1_000) as usize
    } else {
        HISTOGRAM_BUCKETS - 1
    }
}

#[inline]
const fn bucket_upper_bound_us(idx: usize, exact_max: u64) -> u64 {
    if idx < BUCKET_FINE_COUNT {
        idx as u64
    } else if idx < BUCKET_FINE_COUNT + BUCKET_MED_COUNT {
        FINE_END_US + ((idx - BUCKET_FINE_COUNT) as u64) * 10 + 9
    } else if idx < BUCKET_FINE_COUNT + BUCKET_MED_COUNT + BUCKET_COARSE_COUNT {
        MED_END_US + ((idx - BUCKET_FINE_COUNT - BUCKET_MED_COUNT) as u64) * 100 + 99
    } else if idx < HISTOGRAM_BUCKETS - 1 {
        COARSE_END_US
            + ((idx - BUCKET_FINE_COUNT - BUCKET_MED_COUNT - BUCKET_COARSE_COUNT) as u64) * 1_000
            + 999
    } else {
        exact_max
    }
}

fn percentile_from_buckets(
    counts: &[u64; HISTOGRAM_BUCKETS],
    total: u64,
    quantile: f64,
    exact_min: u64,
    exact_max: u64,
) -> u64 {
    let target = ((quantile * total as f64).ceil() as u64).max(1);
    let mut cumulative = 0_u64;
    for (idx, &c) in counts.iter().enumerate() {
        cumulative = cumulative.saturating_add(c);
        if cumulative >= target {
            let bound = bucket_upper_bound_us(idx, exact_max);
            let lo = if exact_min == u64::MAX { 0 } else { exact_min };
            return bound.clamp(lo, exact_max);
        }
    }
    exact_max
}

/// Shared wait-free telemetry sink for the `MIDI -> SPSC -> audio callback` path.
pub struct AudioTelemetry {
    clock: MonotonicClock,
    sample_rate: AtomicU64,
    device_channels: AtomicU64,
    callbacks: AtomicU64,
    buffer_frames_min: AtomicU64,
    buffer_frames_max: AtomicU64,
    buffer_frames_last: AtomicU64,
    buffer_frames_sum: AtomicU64,
    deadline_misses: AtomicU64,
    interval_overruns: AtomicU64,
    last_callback_start_us: AtomicU64,
    midi_events_observed: AtomicU64,
    spsc_recoveries: AtomicU64,
    spsc_dropped_last: AtomicU64,
    spsc_lost_last: AtomicU64,
    backend_underruns: AtomicU64,
    stream_errors: AtomicU64,
    callback_duration_us: LatencyHistogram,
    callback_interval_us: LatencyHistogram,
    midi_to_audio_us: LatencyHistogram,
}

impl AudioTelemetry {
    #[must_use]
    pub fn new(clock: MonotonicClock, sample_rate: u32, device_channels: u16) -> Arc<Self> {
        Arc::new(Self {
            clock,
            sample_rate: AtomicU64::new(u64::from(sample_rate)),
            device_channels: AtomicU64::new(u64::from(device_channels)),
            callbacks: AtomicU64::new(0),
            buffer_frames_min: AtomicU64::new(u64::MAX),
            buffer_frames_max: AtomicU64::new(0),
            buffer_frames_last: AtomicU64::new(0),
            buffer_frames_sum: AtomicU64::new(0),
            deadline_misses: AtomicU64::new(0),
            interval_overruns: AtomicU64::new(0),
            last_callback_start_us: AtomicU64::new(0),
            midi_events_observed: AtomicU64::new(0),
            spsc_recoveries: AtomicU64::new(0),
            spsc_dropped_last: AtomicU64::new(0),
            spsc_lost_last: AtomicU64::new(0),
            backend_underruns: AtomicU64::new(0),
            stream_errors: AtomicU64::new(0),
            callback_duration_us: LatencyHistogram::new(),
            callback_interval_us: LatencyHistogram::new(),
            midi_to_audio_us: LatencyHistogram::new(),
        })
    }

    #[must_use]
    pub fn clock(&self) -> &MonotonicClock {
        &self.clock
    }

    #[inline]
    #[must_use]
    pub fn now_us(&self) -> TimestampUs {
        self.clock.now_us()
    }

    /// Updates stream geometry metadata once negotiated with the audio backend.
    pub fn set_stream_format(&self, sample_rate: u32, device_channels: u16) {
        self.sample_rate
            .store(u64::from(sample_rate), Ordering::Release);
        self.device_channels
            .store(u64::from(device_channels), Ordering::Release);
    }

    /// Records internal software latency for one MIDI event popped on the RT thread.
    #[inline]
    pub fn record_midi_event_latency(
        &self,
        event_timestamp_us: TimestampUs,
        callback_now_us: TimestampUs,
    ) {
        let delta = callback_now_us.saturating_sub(event_timestamp_us);
        self.midi_to_audio_us.record(delta);
        self.midi_events_observed.fetch_add(1, Ordering::Relaxed);
    }

    /// Records one completed audio callback execution (wait-free, zero-alloc).
    #[inline]
    pub fn record_callback(
        &self,
        frames: usize,
        duration_us: u64,
        callback_start_us: u64,
        spsc_dropped: u64,
        spsc_lost: u64,
        recovered: bool,
    ) {
        let frames_u64 = frames as u64;
        self.callbacks.fetch_add(1, Ordering::Relaxed);
        self.buffer_frames_min
            .fetch_min(frames_u64, Ordering::Relaxed);
        self.buffer_frames_max
            .fetch_max(frames_u64, Ordering::Relaxed);
        self.buffer_frames_last.store(frames_u64, Ordering::Relaxed);
        self.buffer_frames_sum
            .fetch_add(frames_u64, Ordering::Relaxed);
        self.callback_duration_us.record(duration_us);

        let sr = self.sample_rate.load(Ordering::Relaxed);
        let budget_us = frames_u64
            .saturating_mul(1_000_000)
            .checked_div(sr)
            .unwrap_or(0);
        if budget_us > 0 && duration_us > budget_us {
            self.deadline_misses.fetch_add(1, Ordering::Relaxed);
        }

        let prev_start = self
            .last_callback_start_us
            .swap(callback_start_us, Ordering::Relaxed);
        if prev_start > 0 && callback_start_us >= prev_start {
            let interval_us = callback_start_us.saturating_sub(prev_start);
            self.callback_interval_us.record(interval_us);
            if budget_us > 0 && interval_us > budget_us.saturating_add(budget_us / 2) {
                self.interval_overruns.fetch_add(1, Ordering::Relaxed);
            }
        }

        self.spsc_dropped_last
            .store(spsc_dropped, Ordering::Relaxed);
        self.spsc_lost_last.store(spsc_lost, Ordering::Relaxed);
        if recovered {
            self.spsc_recoveries.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Records a backend-reported buffer underrun (`cpal::StreamError::BufferUnderrun`).
    #[inline]
    pub fn record_backend_underrun(&self) {
        self.backend_underruns.fetch_add(1, Ordering::Relaxed);
    }

    /// Records any backend stream error callback invocation.
    #[inline]
    pub fn record_stream_error(&self) {
        self.stream_errors.fetch_add(1, Ordering::Relaxed);
    }

    /// Captures an immutable snapshot of all metrics (called off-RT).
    #[must_use]
    pub fn snapshot(&self) -> AudioTelemetrySnapshot {
        let callbacks = self.callbacks.load(Ordering::Relaxed);
        let sample_rate = self.sample_rate.load(Ordering::Acquire);
        let device_channels = self.device_channels.load(Ordering::Acquire);
        let raw_min_frames = self.buffer_frames_min.load(Ordering::Relaxed);
        let buffer_frames_min = if raw_min_frames == u64::MAX {
            0
        } else {
            raw_min_frames
        };
        let buffer_frames_max = self.buffer_frames_max.load(Ordering::Relaxed);
        let buffer_frames_last = self.buffer_frames_last.load(Ordering::Relaxed);
        let buffer_frames_sum = self.buffer_frames_sum.load(Ordering::Relaxed);
        let buffer_frames_avg = if callbacks > 0 {
            buffer_frames_sum as f64 / callbacks as f64
        } else {
            0.0
        };
        let nominal_budget_us = if sample_rate > 0 && buffer_frames_avg > 0.0 {
            (buffer_frames_avg * 1_000_000.0) / sample_rate as f64
        } else {
            0.0
        };

        AudioTelemetrySnapshot {
            sample_rate,
            device_channels,
            callbacks,
            buffer_frames_min,
            buffer_frames_avg,
            buffer_frames_max,
            buffer_frames_last,
            nominal_budget_us,
            deadline_misses: self.deadline_misses.load(Ordering::Relaxed),
            interval_overruns: self.interval_overruns.load(Ordering::Relaxed),
            midi_events_observed: self.midi_events_observed.load(Ordering::Relaxed),
            spsc_recoveries: self.spsc_recoveries.load(Ordering::Relaxed),
            spsc_dropped: self.spsc_dropped_last.load(Ordering::Relaxed),
            spsc_lost: self.spsc_lost_last.load(Ordering::Relaxed),
            backend_underruns: self.backend_underruns.load(Ordering::Relaxed),
            stream_errors: self.stream_errors.load(Ordering::Relaxed),
            callback_duration_us: self.callback_duration_us.snapshot(),
            callback_interval_us: self.callback_interval_us.snapshot(),
            midi_to_audio_us: self.midi_to_audio_us.snapshot(),
        }
    }
}

/// Immutable diagnostic report produced by [`AudioTelemetry::snapshot`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioTelemetrySnapshot {
    pub sample_rate: u64,
    pub device_channels: u64,
    pub callbacks: u64,
    pub buffer_frames_min: u64,
    pub buffer_frames_avg: f64,
    pub buffer_frames_max: u64,
    pub buffer_frames_last: u64,
    pub nominal_budget_us: f64,
    pub deadline_misses: u64,
    pub interval_overruns: u64,
    pub midi_events_observed: u64,
    pub spsc_recoveries: u64,
    pub spsc_dropped: u64,
    pub spsc_lost: u64,
    pub backend_underruns: u64,
    pub stream_errors: u64,
    pub callback_duration_us: HistogramSnapshot,
    pub callback_interval_us: HistogramSnapshot,
    pub midi_to_audio_us: HistogramSnapshot,
}

impl AudioTelemetrySnapshot {
    /// Renders a Markdown summary table suitable for baseline logs.
    #[must_use]
    pub fn format_markdown(&self, context_label: &str) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "### Audio Pipeline Telemetry ({context_label})");
        let _ = writeln!(out, "| Metric | Value |");
        let _ = writeln!(out, "| --- | --- |");
        let _ = writeln!(
            out,
            "| Stream format | {} Hz, {} ch |",
            self.sample_rate, self.device_channels
        );
        let _ = writeln!(out, "| Callbacks observed | {} |", self.callbacks);
        let _ = writeln!(
            out,
            "| Effective buffer size (min / avg / max / last frames) | {} / {:.1} / {} / {} |",
            self.buffer_frames_min,
            self.buffer_frames_avg,
            self.buffer_frames_max,
            self.buffer_frames_last
        );
        let _ = writeln!(
            out,
            "| Nominal callback budget T_budget (us / ms) | {:.1} us ({:.3} ms) |",
            self.nominal_budget_us,
            self.nominal_budget_us / 1_000.0
        );
        let _ = writeln!(
            out,
            "| Callback duration p50 / p99 / p99.9 / max (us) | {} / {} / {} / {} |",
            self.callback_duration_us.p50_us,
            self.callback_duration_us.p99_us,
            self.callback_duration_us.p99_9_us,
            self.callback_duration_us.max_us
        );
        let _ = writeln!(
            out,
            "| Callback interval p50 / p99 / p99.9 / max (us) | {} / {} / {} / {} |",
            self.callback_interval_us.p50_us,
            self.callback_interval_us.p99_us,
            self.callback_interval_us.p99_9_us,
            self.callback_interval_us.max_us
        );
        let _ = writeln!(
            out,
            "| Internal MIDI->SPSC->Audio latency p50 / p99 / p99.9 / max (us, N={}) | {} / {} / {} / {} |",
            self.midi_events_observed,
            self.midi_to_audio_us.p50_us,
            self.midi_to_audio_us.p99_us,
            self.midi_to_audio_us.p99_9_us,
            self.midi_to_audio_us.max_us
        );
        let _ = writeln!(
            out,
            "| Deadline misses (dur > T_budget) | {} |",
            self.deadline_misses
        );
        let _ = writeln!(
            out,
            "| Interval overruns (dt > 1.5 * T_budget) | {} |",
            self.interval_overruns
        );
        let _ = writeln!(
            out,
            "| SPSC dropped / lost / recoveries | {} / {} / {} |",
            self.spsc_dropped, self.spsc_lost, self.spsc_recoveries
        );
        let _ = writeln!(
            out,
            "| Backend underruns (cpal::StreamError::BufferUnderrun) / total stream errors | {} / {} |",
            self.backend_underruns, self.stream_errors
        );
        let _ = writeln!(
            out,
            "\nNote: Internal MIDI->SPSC->Audio latency covers software capture-to-callback only; \
             physical end-to-end latency additionally includes USB/MIDI transport, OS audio engine/WASAPI \
             shared-mode buffering, and DAC conversion."
        );
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn histogram_records_percentiles_and_bounds() {
        let hist = LatencyHistogram::new();
        for v in 1_u64..=1_000 {
            hist.record(v);
        }
        let snap = hist.snapshot();
        assert_eq!(snap.count, 1_000);
        assert_eq!(snap.min_us, 1);
        assert_eq!(snap.max_us, 1_000);
        assert!(
            (snap.p50_us as i64 - 500).abs() <= 10,
            "p50={}",
            snap.p50_us
        );
        assert!(
            (snap.p99_us as i64 - 990).abs() <= 10,
            "p99={}",
            snap.p99_us
        );
        assert!(
            (snap.p99_9_us as i64 - 999).abs() <= 10,
            "p99.9={}",
            snap.p99_9_us
        );
    }

    #[test]
    fn telemetry_tracks_buffers_deadlines_and_midi_latency() {
        let clock = MonotonicClock::new();
        let telemetry = AudioTelemetry::new(clock, 48_000, 2);

        // Budget for 480 frames @ 48 kHz = 10_000 us.
        telemetry.record_midi_event_latency(
            TimestampUs::from_micros(1_000),
            TimestampUs::from_micros(1_650),
        );
        telemetry.record_callback(480, 1_200, 10_000, 0, 0, false);
        telemetry.record_callback(480, 12_500, 20_000, 2, 1, true);
        telemetry.record_backend_underrun();
        telemetry.record_stream_error();

        let snap = telemetry.snapshot();
        assert_eq!(snap.callbacks, 2);
        assert_eq!(snap.buffer_frames_min, 480);
        assert_eq!(snap.buffer_frames_max, 480);
        assert_eq!(snap.deadline_misses, 1);
        assert_eq!(snap.midi_events_observed, 1);
        assert!((snap.midi_to_audio_us.p50_us as i64 - 650).abs() <= 10);
        assert_eq!(snap.spsc_dropped, 2);
        assert_eq!(snap.spsc_lost, 1);
        assert_eq!(snap.spsc_recoveries, 1);
        assert_eq!(snap.backend_underruns, 1);
        assert_eq!(snap.stream_errors, 1);

        let md = snap.format_markdown("unit-test");
        assert!(md.contains("Internal MIDI->SPSC->Audio latency"));
        assert!(md.contains("Deadline misses"));
    }
}
