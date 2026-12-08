//! `rp-synth` — synthesis contract (M2/R05, ADR 0008 D-R05.1/D-R05.2) and the
//! MIDI→synth recovery glue (D-R05.6).
//!
//! The trait is audio-thread-owned (`Send`, not `Sync`); MIDI events reach it
//! through the lock-free SPSC ring in `rp-midi::spsc`. The real backend
//! (rustysynth, `DEC-02`) arrives in R06 behind a feature after the pending
//! audit and Maintainer approval.

pub mod engine;
pub mod null;
pub mod recovery;

pub use engine::SynthEngine;
pub use null::NullSynth;
pub use recovery::{RecoveryStats, recover_all};
