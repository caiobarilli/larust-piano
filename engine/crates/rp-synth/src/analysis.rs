//! Headless audio measurement & baseline analysis (`ADR 0012` Increment 1).
//!
//! Pure safe Rust (`unsafe_code = "forbid"`), zero external dependencies, `f64`
//! accumulation for measurement precision. Never alters synthesis or gain.
//!
//! Methodology:
//! - **Peak (dBFS):** `20 * log10(max(|L|, |R|))`.
//! - **True Peak (dBTP):** 4x oversampled polyphase Blackman-windowed sinc FIR
//!   (48 taps, 12 taps/phase, unity DC gain per phase, aligned with ITU-R BS.1770-4
//!   Annex 2 methodology) evaluated independently on L and R, taking the stereo max.
//! - **RMS (dBFS):** `20 * log10(sqrt(sum(L^2 + R^2) / (2 * N)))`.
//! - **LUFS (Integrated & Momentary max):** ITU-R BS.1770-4 K-weighting (Stage 1
//!   high-shelf pre-filter + Stage 2 RLB high-pass), 400 ms windows with 75 %
//!   overlap (100 ms hop), absolute gate at -70.0 LUFS and relative gate at -10.0 LU.
//! - **Signal health:** exact counts of `NaN`, `Inf`, IEEE-754 subnormal (`f32::is_subnormal`),
//!   sample clipping (`|s| >= 1.0`), and true-peak clipping (`|tp| >= 1.0`).

use std::f64::consts::PI;

const TRUE_PEAK_TAPS_PER_PHASE: usize = 12;
const TRUE_PEAK_PHASES: usize = 4;

/// Summary of loudness, gain staging, and numerical health for a stereo buffer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioAnalysis {
    pub sample_rate: u32,
    pub frames: usize,
    pub peak_linear: f64,
    pub peak_dbfs: f64,
    pub true_peak_linear: f64,
    pub true_peak_dbtp: f64,
    pub rms_linear: f64,
    pub rms_dbfs: f64,
    pub lufs_integrated: f64,
    pub lufs_momentary_max: f64,
    pub sample_clips: u64,
    pub true_peak_clips: u64,
    pub nan_samples: u64,
    pub inf_samples: u64,
    pub subnormal_samples: u64,
}

/// Converts a linear amplitude (`>= 0.0`) to decibels (`-inf` when `<= 0.0`).
#[must_use]
pub fn linear_to_db(linear: f64) -> f64 {
    if linear <= 0.0 || !linear.is_finite() {
        f64::NEG_INFINITY
    } else {
        20.0 * linear.log10()
    }
}

/// Formats a dB / LUFS value compactly (`-inf` when non-finite).
#[must_use]
pub fn format_db(val: f64) -> String {
    if val.is_finite() {
        format!("{val:+.2}")
    } else {
        "-inf".to_string()
    }
}

/// Computes Peak (dBFS), True Peak (dBTP), RMS (dBFS), LUFS (ITU-R BS.1770-4),
/// clipping counts, and numerical health (NaN / Inf / subnormals) over an
/// interleaved stereo `f32` buffer.
#[must_use]
pub fn analyze_interleaved_stereo(interleaved: &[f32], sample_rate: u32) -> AudioAnalysis {
    let frames = interleaved.len() / 2;
    let mut peak_linear = 0.0_f64;
    let mut sum_sq = 0.0_f64;
    let mut sample_clips = 0_u64;
    let mut nan_samples = 0_u64;
    let mut inf_samples = 0_u64;
    let mut subnormal_samples = 0_u64;

    let mut left = Vec::with_capacity(frames);
    let mut right = Vec::with_capacity(frames);

    for pair in interleaved.as_chunks::<2>().0 {
        let l = pair[0];
        let r = pair[1];
        for s in [l, r] {
            if s.is_nan() {
                nan_samples += 1;
            } else if s.is_infinite() {
                inf_samples += 1;
            } else {
                if s.is_subnormal() {
                    subnormal_samples += 1;
                }
                let abs = f64::from(s).abs();
                if abs > peak_linear {
                    peak_linear = abs;
                }
                if abs >= 1.0 {
                    sample_clips += 1;
                }
                sum_sq += abs * abs;
            }
        }
        left.push(if l.is_finite() { f64::from(l) } else { 0.0 });
        right.push(if r.is_finite() { f64::from(r) } else { 0.0 });
    }

    let rms_linear = if frames > 0 {
        (sum_sq / (frames * 2) as f64).sqrt()
    } else {
        0.0
    };

    let (tp_l, tp_clips_l) = measure_channel_true_peak(&left);
    let (tp_r, tp_clips_r) = measure_channel_true_peak(&right);
    let true_peak_linear = tp_l.max(tp_r).max(peak_linear);
    let true_peak_clips = tp_clips_l + tp_clips_r;

    let (lufs_integrated, lufs_momentary_max) = measure_lufs_bs1770(&left, &right, sample_rate);

    AudioAnalysis {
        sample_rate,
        frames,
        peak_linear,
        peak_dbfs: linear_to_db(peak_linear),
        true_peak_linear,
        true_peak_dbtp: linear_to_db(true_peak_linear),
        rms_linear,
        rms_dbfs: linear_to_db(rms_linear),
        lufs_integrated,
        lufs_momentary_max,
        sample_clips,
        true_peak_clips,
        nan_samples,
        inf_samples,
        subnormal_samples,
    }
}

/// Builds the 4-phase, 12-tap-per-phase Blackman-windowed sinc interpolation
/// kernel for 4x True Peak oversampling (unity DC gain per phase).
fn build_true_peak_polyphase_kernel() -> [[f64; TRUE_PEAK_TAPS_PER_PHASE]; TRUE_PEAK_PHASES] {
    let mut kernel = [[0.0_f64; TRUE_PEAK_TAPS_PER_PHASE]; TRUE_PEAK_PHASES];
    // Phase 0: exact sample alignment.
    kernel[0][5] = 1.0;

    let total_taps = (TRUE_PEAK_TAPS_PER_PHASE * TRUE_PEAK_PHASES) as f64;
    for (phase, phase_taps) in kernel.iter_mut().enumerate().skip(1) {
        let frac = phase as f64 / TRUE_PEAK_PHASES as f64;
        let mut sum = 0.0_f64;
        for (tap_idx, slot) in phase_taps.iter_mut().enumerate() {
            // Sample offset relative to tap 5 (center of 12 taps: -5..=6).
            let x = (tap_idx as f64 - 5.0) - frac;
            let sinc = if x.abs() < 1e-12 {
                1.0
            } else {
                let px = PI * x;
                px.sin() / px
            };
            // Symmetric Blackman window across the 48-tap span.
            let pos = (tap_idx * TRUE_PEAK_PHASES + (TRUE_PEAK_PHASES - phase)) as f64;
            let w_arg = 2.0 * PI * pos / total_taps;
            let window = 0.42 - 0.5 * w_arg.cos() + 0.08 * (2.0 * w_arg).cos();
            let coeff = sinc * window;
            *slot = coeff;
            sum += coeff;
        }
        if sum.abs() > 1e-12 {
            for slot in phase_taps.iter_mut() {
                *slot /= sum;
            }
        }
    }
    kernel
}

fn measure_channel_true_peak(samples: &[f64]) -> (f64, u64) {
    if samples.is_empty() {
        return (0.0, 0);
    }
    let kernel = build_true_peak_polyphase_kernel();
    let mut max_abs = 0.0_f64;
    let mut clips = 0_u64;
    let len = samples.len();

    for center in 0..len {
        for phase in &kernel {
            let mut acc = 0.0_f64;
            for (tap_idx, &coeff) in phase.iter().enumerate() {
                if coeff == 0.0 {
                    continue;
                }
                let src_idx = center as isize + tap_idx as isize - 5;
                if src_idx >= 0 && (src_idx as usize) < len {
                    acc += samples[src_idx as usize] * coeff;
                }
            }
            let abs = acc.abs();
            if abs > max_abs {
                max_abs = abs;
            }
            if abs >= 1.0 {
                clips += 1;
            }
        }
    }
    (max_abs, clips)
}

#[derive(Debug, Clone, Copy)]
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl Biquad {
    const fn new(b0: f64, b1: f64, b2: f64, a1: f64, a2: f64) -> Self {
        Self {
            b0,
            b1,
            b2,
            a1,
            a2,
            z1: 0.0,
            z2: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

/// ITU-R BS.1770-4 K-weighting Stage 1 (high-shelf pre-filter) and Stage 2 (RLB high-pass).
fn k_weighting_filters(sample_rate: u32) -> (Biquad, Biquad) {
    if sample_rate == 48_000 {
        let stage1 = Biquad::new(
            1.535_124_859_586_97,
            -2.691_696_189_406_38,
            1.198_392_810_852_85,
            -1.690_659_293_182_41,
            0.732_480_774_215_85,
        );
        let stage2 = Biquad::new(1.0, -2.0, 1.0, -1.990_047_454_833_98, 0.990_072_250_366_21);
        return (stage1, stage2);
    }

    // General sample-rate bilinear transform from BS.1770-4 analog prototypes.
    let fs = f64::from(sample_rate.max(8_000));

    // Stage 1: high-shelf (+3.99984385 dB, f0 = 1681.97445 Hz, Q = 0.70717524)
    let db = 3.999_843_853_973_347_f64;
    let f0_s1 = 1_681.974_450_955_533_f64;
    let q_s1 = 0.707_175_236_955_419_6_f64;
    let k1 = (PI * f0_s1 / fs).tan();
    let vh = 10.0_f64.powf(db / 20.0);
    let vb = vh.powf(0.499_666_774_154_541_6);
    let a0_1 = 1.0 + k1 / q_s1 + k1 * k1;
    let stage1 = Biquad::new(
        (vh + vb * k1 / q_s1 + k1 * k1) / a0_1,
        2.0 * (k1 * k1 - vh) / a0_1,
        (vh - vb * k1 / q_s1 + k1 * k1) / a0_1,
        2.0 * (k1 * k1 - 1.0) / a0_1,
        (1.0 - k1 / q_s1 + k1 * k1) / a0_1,
    );

    // Stage 2: RLB high-pass (f0 = 38.13547 Hz, Q = 0.50032704)
    let f0_s2 = 38.135_470_876_024_44_f64;
    let q_s2 = 0.500_327_037_323_877_3_f64;
    let k2 = (PI * f0_s2 / fs).tan();
    let a0_2 = 1.0 + k2 / q_s2 + k2 * k2;
    let stage2 = Biquad::new(
        1.0,
        -2.0,
        1.0,
        2.0 * (k2 * k2 - 1.0) / a0_2,
        (1.0 - k2 / q_s2 + k2 * k2) / a0_2,
    );
    (stage1, stage2)
}

fn measure_lufs_bs1770(left: &[f64], right: &[f64], sample_rate: u32) -> (f64, f64) {
    let n = left.len().min(right.len());
    if n == 0 || sample_rate == 0 {
        return (f64::NEG_INFINITY, f64::NEG_INFINITY);
    }

    let (mut l1, mut l2) = k_weighting_filters(sample_rate);
    let (mut r1, mut r2) = k_weighting_filters(sample_rate);

    let mut sq_l = Vec::with_capacity(n);
    let mut sq_r = Vec::with_capacity(n);
    for i in 0..n {
        let yl = l2.process(l1.process(left[i]));
        let yr = r2.process(r1.process(right[i]));
        sq_l.push(yl * yl);
        sq_r.push(yr * yr);
    }

    let block_len = ((f64::from(sample_rate) * 0.4).round() as usize).max(1);
    let hop_len = ((f64::from(sample_rate) * 0.1).round() as usize).max(1);

    let mut block_powers = Vec::new();
    if n < block_len {
        let z_l = sq_l.iter().sum::<f64>() / n as f64;
        let z_r = sq_r.iter().sum::<f64>() / n as f64;
        block_powers.push(z_l + z_r);
    } else {
        let mut start = 0;
        while start + block_len <= n {
            let z_l = sq_l[start..start + block_len].iter().sum::<f64>() / block_len as f64;
            let z_r = sq_r[start..start + block_len].iter().sum::<f64>() / block_len as f64;
            block_powers.push(z_l + z_r);
            start += hop_len;
        }
    }

    let mut momentary_max = f64::NEG_INFINITY;
    for &p in &block_powers {
        if p > 0.0 {
            let lufs = -0.691 + 10.0 * p.log10();
            if lufs > momentary_max {
                momentary_max = lufs;
            }
        }
    }

    // Absolute gate at -70.0 LUFS.
    let abs_threshold_power = 10.0_f64.powf((-70.0 + 0.691) / 10.0);
    let above_abs: Vec<f64> = block_powers
        .iter()
        .copied()
        .filter(|&p| p > abs_threshold_power)
        .collect();
    if above_abs.is_empty() {
        return (f64::NEG_INFINITY, momentary_max);
    }
    let ungated_mean = above_abs.iter().sum::<f64>() / above_abs.len() as f64;
    let rel_threshold_lufs = (-0.691 + 10.0 * ungated_mean.log10()) - 10.0;
    let rel_threshold_power = 10.0_f64.powf((rel_threshold_lufs + 0.691) / 10.0);

    let above_rel: Vec<f64> = above_abs
        .into_iter()
        .filter(|&p| p > rel_threshold_power)
        .collect();
    if above_rel.is_empty() {
        return (f64::NEG_INFINITY, momentary_max);
    }
    let gated_mean = above_rel.iter().sum::<f64>() / above_rel.len() as f64;
    let integrated = -0.691 + 10.0 * gated_mean.log10();
    (integrated, momentary_max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyzes_1khz_stereo_sine_peak_rms_true_peak_and_lufs() {
        let sr = 48_000_u32;
        let frames = sr as usize; // 1.0 s
        let amp = 0.5_f32; // -6.02 dBFS peak, -9.03 dBFS RMS
        let mut interleaved = Vec::with_capacity(frames * 2);
        for i in 0..frames {
            let s = amp * (2.0 * std::f32::consts::PI * 1000.0 * (i as f32) / sr as f32).sin();
            interleaved.push(s);
            interleaved.push(s);
        }

        let res = analyze_interleaved_stereo(&interleaved, sr);
        assert!(
            (res.peak_dbfs - (-6.02)).abs() < 0.05,
            "peak={}",
            res.peak_dbfs
        );
        assert!(
            (res.true_peak_dbtp - (-6.02)).abs() < 0.08,
            "tp={}",
            res.true_peak_dbtp
        );
        assert!(
            (res.rms_dbfs - (-9.03)).abs() < 0.05,
            "rms={}",
            res.rms_dbfs
        );
        // Per ITU-R BS.1770-4, K-weighting has +0.691 dB gain at 1 kHz, canceling
        // the -0.691 offset so a -6.02 dBFS peak stereo 1 kHz sine reads -6.02 LUFS.
        assert!(
            (res.lufs_integrated - (-6.02)).abs() < 0.05,
            "lufs={}",
            res.lufs_integrated
        );
        assert_eq!(res.sample_clips, 0);
        assert_eq!(res.true_peak_clips, 0);
        assert_eq!(res.nan_samples, 0);
        assert_eq!(res.inf_samples, 0);
        assert_eq!(res.subnormal_samples, 0);
    }

    #[test]
    fn true_peak_detects_intersample_peak_above_sample_peak() {
        // fs/4 sine sampled at 45 deg: sample values are +-0.7071 (-3.01 dBFS),
        // while true continuous inter-sample peak is 1.000 (0.00 dBTP).
        let sr = 48_000_u32;
        let frames = 256;
        let mut interleaved = Vec::with_capacity(frames * 2);
        for i in 0..frames {
            let phase = (std::f32::consts::FRAC_PI_4) + (i as f32) * std::f32::consts::FRAC_PI_2;
            let s = phase.sin();
            interleaved.push(s);
            interleaved.push(s);
        }

        let res = analyze_interleaved_stereo(&interleaved, sr);
        assert!(
            (res.peak_dbfs - (-3.01)).abs() < 0.05,
            "sample peak={}",
            res.peak_dbfs
        );
        assert!(
            res.true_peak_dbtp > -0.25,
            "expected inter-sample true peak near 0 dBTP, got {}",
            res.true_peak_dbtp
        );
    }

    #[test]
    fn detects_nan_inf_subnormal_and_clipping() {
        let tiny_subnormal = f32::from_bits(1);
        assert!(tiny_subnormal.is_subnormal());
        let buf = [
            1.05_f32,
            -1.2_f32,
            f32::NAN,
            f32::INFINITY,
            tiny_subnormal,
            0.0,
        ];
        let res = analyze_interleaved_stereo(&buf, 48_000);
        assert_eq!(res.sample_clips, 2);
        assert_eq!(res.nan_samples, 1);
        assert_eq!(res.inf_samples, 1);
        assert_eq!(res.subnormal_samples, 1);
    }
}
