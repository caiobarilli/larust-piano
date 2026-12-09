//! Raw MIDI velocity profiling & histogram (`ADR 0012` Increment 1).
//!
//! Captures original MIDI `NoteOn` velocities (`1..=127`) without applying any
//! curve, scaling, or remapping. `NoteOn(velocity == 0)` is ignored as `NoteOff`
//! per MIDI 1.0 specification.

use std::fmt::Write as _;

use rp_core::MidiMessage;

/// Target dynamic level for velocity baseline capture (`N >= 100` attacks each).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DynamicLevel {
    Pp,
    Mf,
    Ff,
}

impl DynamicLevel {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pp => "pp (pianissimo)",
            Self::Mf => "mf (mezzo-forte)",
            Self::Ff => "ff (fortissimo)",
        }
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "pp" => Ok(Self::Pp),
            "mf" => Ok(Self::Mf),
            "ff" => Ok(Self::Ff),
            other => Err(format!(
                "invalid dynamic '{other}': expected pp, mf, ff, or all"
            )),
        }
    }
}

/// Summary statistics and 16-bin intensity histogram for raw MIDI velocities.
#[derive(Debug, Clone, PartialEq)]
pub struct VelocityProfileSummary {
    pub count: usize,
    pub min: u8,
    pub p10: u8,
    pub p50: u8,
    pub p90: u8,
    pub max: u8,
    pub mean: f64,
    /// Exact per-velocity occurrence counts for `0..=127`.
    pub exact_counts: [u32; 128],
    /// 16 coarse bins: bin 0 = `1..=8`, bin 1 = `9..=16`, ..., bin 15 = `121..=127`.
    pub bins_8: [u32; 16],
}

/// Accumulator for raw MIDI `NoteOn` velocities (zero curve / zero remapping).
#[derive(Debug, Default, Clone)]
pub struct VelocityCollector {
    samples: Vec<u8>,
}

impl VelocityCollector {
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            samples: Vec::with_capacity(capacity),
        }
    }

    /// Records a raw MIDI message; accepts only `NoteOn` with `velocity > 0`.
    /// Returns `Some(raw_velocity)` when an attack was recorded.
    pub fn record_message(&mut self, msg: MidiMessage) -> Option<u8> {
        match msg {
            MidiMessage::NoteOn { velocity, .. } if !velocity.is_zero() => {
                let raw = velocity.as_u8();
                self.samples.push(raw);
                Some(raw)
            }
            _ => None,
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.samples.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    #[must_use]
    pub fn summarize(&self) -> VelocityProfileSummary {
        if self.samples.is_empty() {
            return VelocityProfileSummary {
                count: 0,
                min: 0,
                p10: 0,
                p50: 0,
                p90: 0,
                max: 0,
                mean: 0.0,
                exact_counts: [0; 128],
                bins_8: [0; 16],
            };
        }

        let mut sorted = self.samples.clone();
        sorted.sort_unstable();

        let mut exact_counts = [0_u32; 128];
        let mut bins_8 = [0_u32; 16];
        let mut sum = 0_u64;
        for &v in &sorted {
            exact_counts[usize::from(v)] += 1;
            let bin = (usize::from(v.saturating_sub(1)) / 8).min(15);
            bins_8[bin] += 1;
            sum += u64::from(v);
        }

        VelocityProfileSummary {
            count: sorted.len(),
            min: sorted[0],
            p10: percentile_u8(&sorted, 10.0),
            p50: percentile_u8(&sorted, 50.0),
            p90: percentile_u8(&sorted, 90.0),
            max: *sorted.last().unwrap_or(&0),
            mean: sum as f64 / sorted.len() as f64,
            exact_counts,
            bins_8,
        }
    }
}

fn percentile_u8(sorted: &[u8], pct: f64) -> u8 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = ((pct / 100.0) * (sorted.len() - 1) as f64).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

impl VelocityProfileSummary {
    /// Formats a Markdown report with summary statistics and ASCII histogram.
    #[must_use]
    pub fn format_markdown(&self, port: &str, dynamic: DynamicLevel) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "### Raw MIDI Velocity Profile — {}", dynamic.as_str());
        let _ = writeln!(out, "| Metric | Value |");
        let _ = writeln!(out, "| --- | --- |");
        let _ = writeln!(out, "| Port | `{port}` |");
        let _ = writeln!(out, "| Dynamic | {} |", dynamic.as_str());
        let _ = writeln!(out, "| Attacks (NoteOn, vel > 0) | {} |", self.count);
        let _ = writeln!(out, "| Min / Max | {} / {} |", self.min, self.max);
        let _ = writeln!(
            out,
            "| p10 / p50 / p90 | {} / {} / {} |",
            self.p10, self.p50, self.p90
        );
        let _ = writeln!(out, "| Mean | {:.2} |", self.mean);
        let _ = writeln!(
            out,
            "\n#### Intensity Histogram (raw MIDI 1..=127, 8-unit bins)\n"
        );
        let _ = writeln!(out, "| Bin | Count | % | Bar |");
        let _ = writeln!(out, "| --- | ---: | ---: | --- |");

        let max_bin = self.bins_8.iter().copied().max().unwrap_or(1).max(1);
        for (i, &count) in self.bins_8.iter().enumerate() {
            let lo = i * 8 + 1;
            let hi = ((i + 1) * 8).min(127);
            let pct = if self.count > 0 {
                (count as f64 / self.count as f64) * 100.0
            } else {
                0.0
            };
            let bar_len = ((u64::from(count) * 24) / u64::from(max_bin)) as usize;
            let bar = "#".repeat(bar_len);
            let _ = writeln!(
                out,
                "| {lo:>3}..={hi:<3} | {count} | {pct:5.1}% | `{bar}` |"
            );
        }
        let _ = writeln!(
            out,
            "\nNote: Raw MIDI velocities recorded without VelocityCurve or remapping \
             (AKAI MPK Mini = development controller; Casio 88-key reserved for final validation)."
        );
        out
    }
}

#[cfg(test)]
mod tests {
    use rp_core::{Channel, Note, Velocity};

    use super::*;

    #[test]
    fn collects_only_nonzero_note_on_and_computes_percentiles() {
        let mut col = VelocityCollector::with_capacity(100);
        let ch0 = Channel::new(0).expect("valid");
        let c4 = Note::new(60).expect("valid");

        // Ignored: NoteOn(vel=0) and NoteOff.
        assert_eq!(
            col.record_message(MidiMessage::NoteOn {
                channel: ch0,
                note: c4,
                velocity: Velocity::new(0).expect("v"),
            }),
            None
        );
        assert_eq!(
            col.record_message(MidiMessage::NoteOff {
                channel: ch0,
                note: c4,
                velocity: Velocity::new(64).expect("v"),
            }),
            None
        );

        for v in 1_u8..=100 {
            assert_eq!(
                col.record_message(MidiMessage::NoteOn {
                    channel: ch0,
                    note: c4,
                    velocity: Velocity::new(v).expect("v"),
                }),
                Some(v)
            );
        }

        let summary = col.summarize();
        assert_eq!(summary.count, 100);
        assert_eq!(summary.min, 1);
        assert_eq!(summary.max, 100);
        assert_eq!(summary.p10, 11);
        assert_eq!(summary.p50, 51);
        assert_eq!(summary.p90, 90);
        assert_eq!(summary.bins_8.iter().sum::<u32>(), 100);

        let md = summary.format_markdown("MPK Mini Mk II", DynamicLevel::Mf);
        assert!(md.contains("p10 / p50 / p90"));
        assert!(md.contains("Raw MIDI velocities recorded without VelocityCurve"));
    }
}
