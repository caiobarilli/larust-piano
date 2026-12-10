//! Wait-free, per-sample smoothed master gain and peak/clipping metering
//! (`ADR 0012` Décision 2, `dsp-for-vibecoders` Rules #2, #3, #5, #11).
//!
//! Guarantees (`unsafe_code = "forbid"`):
//! - Zero heap allocations, zero locks, zero I/O on the RT audio thread.
//! - Exponential one-pole per-sample smoothing (`alpha = exp(-1 / (tau * fs))`)
//!   eliminates zipper noise on arbitrary gain changes.
//! - Snap-to-target epsilon (`1e-7`) prevents subnormal/denormal tails in the
//!   smoother when ramping down to `0.0`.
//! - Stereo-linked peak detection (`max(|L|, |R|)`) and exact clipping sample
//!   accounting (`|s| >= 1.0`) published via `AtomicU32` / `AtomicU64`.
//! - Transparent unity default (`1.0` = `0.0 dB`): does not alter synthesis
//!   unless adjusted by the user.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// Default one-pole smoothing time constant (`15 ms`, eliminating zipper noise).
pub const DEFAULT_SMOOTHING_TAU_SECS: f32 = 0.015;
/// Lower UI gain slider bound in dB (values `<= MIN_GAIN_DB` mute to `0.0` linear).
pub const MIN_GAIN_DB: f32 = -48.0;
/// Upper UI gain slider bound in dB (`+24 dB` ~= `15.85x` linear).
pub const MAX_GAIN_DB: f32 = 24.0;
/// Safety linear ceiling for finite gain values.
pub const MAX_GAIN_LINEAR: f32 = 16.0;

const SNAP_EPSILON: f32 = 1.0e-7;

/// Wait-free atomic control and metering bridge between UI and audio RT thread.
#[derive(Debug)]
pub struct MasterGainControl {
    target_gain_bits: AtomicU32,
    peak_bits: AtomicU32,
    clip_samples: AtomicU64,
}

impl MasterGainControl {
    /// Creates a control initialized to unity gain (`1.0` = `0.0 dB`).
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            target_gain_bits: AtomicU32::new(1.0_f32.to_bits()),
            peak_bits: AtomicU32::new(0.0_f32.to_bits()),
            clip_samples: AtomicU64::new(0),
        })
    }

    /// Sets the target linear gain (`0.0..=MAX_GAIN_LINEAR`, non-finite -> `0.0`).
    pub fn set_gain_linear(&self, linear: f32) {
        let clamped = if linear.is_finite() {
            linear.clamp(0.0, MAX_GAIN_LINEAR)
        } else {
            0.0
        };
        self.target_gain_bits
            .store(clamped.to_bits(), Ordering::Release);
    }

    /// Sets the target gain in decibels (`<= MIN_GAIN_DB` mutes to `0.0` linear).
    pub fn set_gain_db(&self, db: f32) {
        if !db.is_finite() || db <= MIN_GAIN_DB {
            self.set_gain_linear(0.0);
        } else {
            let clamped_db = db.clamp(MIN_GAIN_DB, MAX_GAIN_DB);
            self.set_gain_linear(10.0_f32.powf(clamped_db / 20.0));
        }
    }

    /// Reads the current target linear gain (wait-free).
    #[inline]
    #[must_use]
    pub fn target_gain_linear(&self) -> f32 {
        f32::from_bits(self.target_gain_bits.load(Ordering::Acquire))
    }

    /// Reads the current target gain in dB (`-inf` when muted).
    #[must_use]
    pub fn target_gain_db(&self) -> f32 {
        let lin = self.target_gain_linear();
        if lin <= 0.0 {
            f32::NEG_INFINITY
        } else {
            20.0 * lin.log10()
        }
    }

    /// Atomically reads and resets the highest stereo linear peak observed since
    /// the previous UI poll.
    #[must_use]
    pub fn take_peak_linear(&self) -> f32 {
        f32::from_bits(self.peak_bits.swap(0.0_f32.to_bits(), Ordering::AcqRel))
    }

    /// Non-destructive read of the current peak hold linear value.
    #[must_use]
    pub fn peak_linear(&self) -> f32 {
        f32::from_bits(self.peak_bits.load(Ordering::Acquire))
    }

    /// Total number of output samples that reached or exceeded full scale (`|s| >= 1.0`).
    #[must_use]
    pub fn clip_samples(&self) -> u64 {
        self.clip_samples.load(Ordering::Relaxed)
    }

    /// Resets the cumulative clipping sample counter (called from UI).
    pub fn reset_clip_counter(&self) {
        self.clip_samples.store(0, Ordering::Relaxed);
    }

    #[inline]
    fn publish_metering(&self, block_peak: f32, clips: u64) {
        if block_peak > 0.0 && block_peak.is_finite() {
            let mut prev_bits = self.peak_bits.load(Ordering::Relaxed);
            while block_peak > f32::from_bits(prev_bits) {
                match self.peak_bits.compare_exchange_weak(
                    prev_bits,
                    block_peak.to_bits(),
                    Ordering::Release,
                    Ordering::Relaxed,
                ) {
                    Ok(_) => break,
                    Err(actual) => prev_bits = actual,
                }
            }
        }
        if clips > 0 {
            self.clip_samples.fetch_add(clips, Ordering::Relaxed);
        }
    }
}

/// Real-time audio-thread gain smoother and peak/clipping meter.
#[derive(Debug, Clone)]
pub struct MasterGainProcessor {
    control: Arc<MasterGainControl>,
    current_gain: f32,
    alpha: f32,
}

impl MasterGainProcessor {
    #[must_use]
    pub fn new(control: Arc<MasterGainControl>, sample_rate: u32) -> Self {
        Self::with_tau(control, sample_rate, DEFAULT_SMOOTHING_TAU_SECS)
    }

    #[must_use]
    pub fn with_tau(control: Arc<MasterGainControl>, sample_rate: u32, tau_secs: f32) -> Self {
        let initial = control.target_gain_linear();
        let alpha = compute_smoothing_alpha(sample_rate, tau_secs);
        Self {
            control,
            current_gain: initial,
            alpha,
        }
    }

    #[must_use]
    pub const fn alpha(&self) -> f32 {
        self.alpha
    }

    #[must_use]
    pub const fn current_gain(&self) -> f32 {
        self.current_gain
    }

    /// Applies per-sample smoothed master gain in-place to `frames` of
    /// interleaved stereo `f32` audio and updates peak/clipping atomics.
    /// Zero allocations, zero locks, zero I/O.
    #[inline]
    pub fn process_interleaved_stereo(&mut self, stereo: &mut [f32], frames: usize) {
        let safe_frames = frames.min(stereo.len() / 2);
        if safe_frames == 0 {
            return;
        }
        let target = self.control.target_gain_linear();
        let alpha = self.alpha;
        let mut gain = self.current_gain;
        let mut block_peak = 0.0_f32;
        let mut clips = 0_u64;

        for pair in stereo[..safe_frames * 2].as_chunks_mut::<2>().0 {
            if (gain - target).abs() <= SNAP_EPSILON {
                gain = target;
            } else {
                gain = target + alpha * (gain - target);
            }
            let l = pair[0] * gain;
            let r = pair[1] * gain;
            pair[0] = l;
            pair[1] = r;

            let al = l.abs();
            let ar = r.abs();
            if al > block_peak {
                block_peak = al;
            }
            if ar > block_peak {
                block_peak = ar;
            }
            if al >= 1.0 {
                clips += 1;
            }
            if ar >= 1.0 {
                clips += 1;
            }
        }

        self.current_gain = gain;
        self.control.publish_metering(block_peak, clips);
    }
}

/// Computes `alpha = exp(-1 / (tau * fs))` in `f64` for accuracy.
#[must_use]
pub fn compute_smoothing_alpha(sample_rate: u32, tau_secs: f32) -> f32 {
    if sample_rate == 0 || !tau_secs.is_finite() || tau_secs <= 0.0 {
        return 0.0;
    }
    (-1.0_f64 / (f64::from(tau_secs) * f64::from(sample_rate))).exp() as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Anti-Goodhart Rule #11: prime block-size invariance (`1, 3, 7, 13, 37, 113, 257, 512`).
    #[test]
    fn prime_block_sizes_produce_bit_exact_identical_output() {
        let total_frames = 1024;
        let mut input = vec![0.0_f32; total_frames * 2];
        for i in 0..total_frames {
            let phase = 2.0 * std::f32::consts::PI * 440.0 * (i as f32) / 48_000.0;
            input[i * 2] = 0.25 * phase.sin();
            input[i * 2 + 1] = 0.25 * phase.cos();
        }

        // Reference: single 1024-frame block with gain step 1.0 -> 2.0.
        let ctrl_ref = MasterGainControl::new();
        let mut proc_ref = MasterGainProcessor::new(Arc::clone(&ctrl_ref), 48_000);
        ctrl_ref.set_gain_linear(2.0);
        let mut out_ref = input.clone();
        proc_ref.process_interleaved_stereo(&mut out_ref, total_frames);

        for block_size in [1_usize, 3, 7, 13, 37, 113, 257, 512] {
            let ctrl = MasterGainControl::new();
            let mut proc = MasterGainProcessor::new(Arc::clone(&ctrl), 48_000);
            ctrl.set_gain_linear(2.0);
            let mut out = input.clone();
            let mut offset = 0;
            while offset < total_frames {
                let n = (total_frames - offset).min(block_size);
                proc.process_interleaved_stereo(&mut out[offset * 2..(offset + n) * 2], n);
                offset += n;
            }
            assert_eq!(
                out, out_ref,
                "block size {block_size} diverged from monolithic 1024-frame reference"
            );
        }
    }

    /// Anti-Goodhart Rule #5 & #11: slew-rate / click detector on abrupt gain jump.
    #[test]
    fn abrupt_gain_step_is_smooth_without_zipper_clicks() {
        let sr = 48_000_u32;
        let ctrl = MasterGainControl::new();
        ctrl.set_gain_linear(0.0);
        let mut proc = MasterGainProcessor::new(Arc::clone(&ctrl), sr);

        // Abrupt step 0.0 -> 2.0 (+6 dB) on a DC signal of 0.5.
        ctrl.set_gain_linear(2.0);
        let frames = 4_800; // 100 ms
        let mut buf = vec![0.5_f32; frames * 2];
        proc.process_interleaved_stereo(&mut buf, frames);

        // Maximum sample-to-sample slew must be bounded by (1 - alpha) * step * input.
        let expected_max_step = (1.0 - proc.alpha()) * 2.0 * 0.5 + 1e-5;
        let mut prev = 0.0_f32;
        for pair in buf.as_chunks::<2>().0 {
            let delta = (pair[0] - prev).abs();
            assert!(
                delta <= expected_max_step,
                "zipper click detected: sample delta {delta} > max {expected_max_step}"
            );
            prev = pair[0];
        }
        // After 100 ms (~6.7 * tau), gain must have converged close to 2.0 (output ~1.0).
        assert!((buf[(frames - 1) * 2] - 1.0).abs() < 0.002);
    }

    /// Anti-Goodhart: ramp down to 0.0 produces zero NaN, Inf, or subnormals.
    #[test]
    fn mute_ramp_converges_cleanly_with_zero_subnormals_and_tracks_clipping() {
        let sr = 48_000_u32;
        let ctrl = MasterGainControl::new();
        ctrl.set_gain_linear(4.0); // +12 dB
        let mut proc = MasterGainProcessor::new(Arc::clone(&ctrl), sr);

        // 0.4 * 4.0 = 1.6 -> clips both L and R on every frame.
        let mut hot = vec![0.4_f32; 64 * 2];
        proc.process_interleaved_stereo(&mut hot, 64);
        assert_eq!(ctrl.clip_samples(), 128);
        assert!((ctrl.take_peak_linear() - 1.6).abs() < 1e-5);
        assert_eq!(ctrl.peak_linear(), 0.0);

        ctrl.reset_clip_counter();
        assert_eq!(ctrl.clip_samples(), 0);

        // Ramp to 0.0 for 1 second -> snap epsilon must prevent subnormals.
        ctrl.set_gain_linear(0.0);
        let mut tail = vec![0.25_f32; sr as usize * 2];
        proc.process_interleaved_stereo(&mut tail, sr as usize);
        assert!(tail.iter().all(|s| s.is_finite() && !s.is_subnormal()));
        assert_eq!(proc.current_gain(), 0.0);
    }
}
