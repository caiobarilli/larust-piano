//! Real-time SoundFont 2 synthesis adapter over `rustysynth` (`ADR 0006` DEC-02,
//! `ADR 0011` R06.1).
//!
//! Guarantees (`unsafe_code = "forbid"`):
//! - Zero heap allocations, zero locks, zero syscalls in `render()` and all
//!   MIDI event methods (verified by `tests/rt_zero_alloc.rs` via `dhat`).
//! - Pre-allocated planar scratch buffers bridged into interleaved stereo `out`
//!   for arbitrary callback frame counts (invariant `l.len() == r.len()`).
//! - Pure GM1 `BankSelect` filtering (`R2-Q4`): ignores CC0/CC32 so channels
//!   `0..=8, 10..=15` remain on Bank 0 and Channel 9 remains on Bank 128.
//! - Zero-alloc CC66 (Sostenuto) hold deferral and CC67 (Soft / Una Corda)
//!   velocity scaling, because `rustysynth 1.3.8` ignores CC66/CC67 upstream.

use std::fmt;
use std::sync::Arc;

use rp_core::{Channel, ControlValue, Note, Pedal, PitchBend, Program, Velocity};
use rustysynth::{SoundFont, Synthesizer, SynthesizerError, SynthesizerSettings};

use crate::engine::{ReleaseMode, SynthEngine};

const CHANNEL_COUNT: usize = 16;
const NOTE_COUNT: usize = 128;
const DEFAULT_BLOCK_SIZE: usize = 64;
const DEFAULT_POLYPHONY: usize = 128;
const MIN_SCRATCH_FRAMES: usize = 256;

/// Configuration for [`RustySynthEngine`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RustySynthConfig {
    /// Output sample rate in Hz (`16_000..=192_000`).
    pub sample_rate: u32,
    /// Internal DSP block size in frames (`8..=1024`, default `64`).
    pub block_size: usize,
    /// Pre-allocated polyphony voice pool (`8..=256`, default `128`).
    pub maximum_polyphony: usize,
    /// Enable built-in Freeverb reverb and chorus DSP.
    pub enable_reverb_and_chorus: bool,
}

impl RustySynthConfig {
    #[must_use]
    pub const fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate,
            block_size: DEFAULT_BLOCK_SIZE,
            maximum_polyphony: DEFAULT_POLYPHONY,
            enable_reverb_and_chorus: true,
        }
    }
}

/// Errors produced when constructing a [`RustySynthEngine`].
#[derive(Debug)]
pub enum RustySynthError {
    InvalidSampleRate(u32),
    SynthesizerInit(SynthesizerError),
}

impl fmt::Display for RustySynthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSampleRate(sr) => {
                write!(f, "invalid sample rate {sr}: expected 16000..=192000 Hz")
            }
            Self::SynthesizerInit(err) => write!(f, "rustysynth initialization error: {err}"),
        }
    }
}

impl std::error::Error for RustySynthError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PedalAction {
    Pressed,
    Released,
}

impl PedalAction {
    const fn from_control(value: ControlValue) -> Self {
        if value.is_pressed() {
            Self::Pressed
        } else {
            Self::Released
        }
    }
}

/// Real-time `SynthEngine` backed by `rustysynth::Synthesizer`.
pub struct RustySynthEngine {
    synth: Synthesizer,
    sample_rate: u32,
    scratch_l: Box<[f32]>,
    scratch_r: Box<[f32]>,
    // Zero-alloc pedal emulation state for CC66 (Sostenuto) and CC67 (Soft).
    physically_held: [[bool; NOTE_COUNT]; CHANNEL_COUNT],
    sostenuto_held: [[bool; NOTE_COUNT]; CHANNEL_COUNT],
    sostenuto_pedal: [bool; CHANNEL_COUNT],
    soft_pedal: [bool; CHANNEL_COUNT],
}

impl RustySynthEngine {
    /// Builds a real-time synthesizer from an already-validated [`SoundFont`].
    pub fn from_soundfont(
        sound_font: Arc<SoundFont>,
        config: RustySynthConfig,
    ) -> Result<Self, RustySynthError> {
        let sample_rate_i32 = i32::try_from(config.sample_rate)
            .map_err(|_| RustySynthError::InvalidSampleRate(config.sample_rate))?;
        let mut settings = SynthesizerSettings::new(sample_rate_i32);
        settings.block_size = config.block_size;
        settings.maximum_polyphony = config.maximum_polyphony;
        settings.enable_reverb_and_chorus = config.enable_reverb_and_chorus;

        let synth =
            Synthesizer::new(&sound_font, &settings).map_err(RustySynthError::SynthesizerInit)?;
        let scratch_len = config.block_size.max(MIN_SCRATCH_FRAMES);

        Ok(Self {
            synth,
            sample_rate: config.sample_rate,
            scratch_l: vec![0.0_f32; scratch_len].into_boxed_slice(),
            scratch_r: vec![0.0_f32; scratch_len].into_boxed_slice(),
            physically_held: [[false; NOTE_COUNT]; CHANNEL_COUNT],
            sostenuto_held: [[false; NOTE_COUNT]; CHANNEL_COUNT],
            sostenuto_pedal: [false; CHANNEL_COUNT],
            soft_pedal: [false; CHANNEL_COUNT],
        })
    }

    #[must_use]
    pub fn maximum_polyphony(&self) -> usize {
        self.synth.get_maximum_polyphony()
    }

    #[must_use]
    pub fn block_size(&self) -> usize {
        self.synth.get_block_size()
    }

    #[must_use]
    pub fn reverb_and_chorus_enabled(&self) -> bool {
        self.synth.get_enable_reverb_and_chorus()
    }

    fn handle_sostenuto(&mut self, channel: Channel, action: PedalAction) {
        let ch = channel.as_usize();
        match action {
            PedalAction::Pressed if !self.sostenuto_pedal[ch] => {
                // Capture only notes physically held when sostenuto goes down.
                self.sostenuto_held[ch] = self.physically_held[ch];
                self.sostenuto_pedal[ch] = true;
            }
            PedalAction::Released if self.sostenuto_pedal[ch] => {
                for key in 0..NOTE_COUNT {
                    if self.sostenuto_held[ch][key] {
                        self.sostenuto_held[ch][key] = false;
                        if !self.physically_held[ch][key] {
                            self.synth.note_off(i32::from(channel.as_u8()), key as i32);
                        }
                    }
                }
                self.sostenuto_pedal[ch] = false;
            }
            PedalAction::Pressed => {
                self.sostenuto_pedal[ch] = true;
            }
            PedalAction::Released => {
                self.sostenuto_pedal[ch] = false;
            }
        }
    }

    fn clear_pedal_emulation_channel(&mut self, channel: Channel) {
        let ch = channel.as_usize();
        self.physically_held[ch] = [false; NOTE_COUNT];
        self.sostenuto_held[ch] = [false; NOTE_COUNT];
        self.sostenuto_pedal[ch] = false;
        self.soft_pedal[ch] = false;
    }

    fn clear_all_pedal_emulation(&mut self) {
        self.physically_held = [[false; NOTE_COUNT]; CHANNEL_COUNT];
        self.sostenuto_held = [[false; NOTE_COUNT]; CHANNEL_COUNT];
        self.sostenuto_pedal = [false; CHANNEL_COUNT];
        self.soft_pedal = [false; CHANNEL_COUNT];
    }
}

impl SynthEngine for RustySynthEngine {
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn note_on(&mut self, channel: Channel, note: Note, velocity: Velocity) {
        if velocity.is_zero() {
            self.note_off(channel, note);
            return;
        }
        let ch = channel.as_usize();
        let key = note.as_usize();
        self.physically_held[ch][key] = true;
        // Re-triggering a note clears prior sostenuto capture on that key.
        self.sostenuto_held[ch][key] = false;

        let raw_vel = velocity.as_u8();
        let scaled_vel = if self.soft_pedal[ch] {
            ((u16::from(raw_vel) * 4) / 5).max(1) as u8
        } else {
            raw_vel
        };

        self.synth.note_on(
            i32::from(channel.as_u8()),
            i32::from(note.as_u8()),
            i32::from(scaled_vel),
        );
    }

    fn note_off(&mut self, channel: Channel, note: Note) {
        let ch = channel.as_usize();
        let key = note.as_usize();
        self.physically_held[ch][key] = false;
        // Defer note_off to rustysynth while this key is captured by CC66 sostenuto.
        if self.sostenuto_held[ch][key] {
            return;
        }
        self.synth
            .note_off(i32::from(channel.as_u8()), i32::from(note.as_u8()));
    }

    fn control_change(&mut self, channel: Channel, controller: u8, value: ControlValue) {
        let cc = controller & 0x7F;
        let val = value.as_u8() & 0x7F;

        match cc {
            // R2-Q4: pure GM1 in v1 — ignore BankSelect MSB/LSB so melodic
            // channels stay on Bank 0 and Channel 9 stays on Bank 128.
            Pedal::CC_BANK_SELECT_MSB | Pedal::CC_BANK_SELECT_LSB => {}
            Pedal::CC_SOSTENUTO => {
                self.handle_sostenuto(channel, PedalAction::from_control(value));
            }
            Pedal::CC_SOFT => {
                self.soft_pedal[channel.as_usize()] = value.is_pressed();
            }
            Pedal::CC_ALL_SOUND_OFF | Pedal::CC_ALL_NOTES_OFF => {
                self.clear_pedal_emulation_channel(channel);
                self.synth.process_midi_message(
                    i32::from(channel.as_u8()),
                    0xB0,
                    i32::from(cc),
                    i32::from(val),
                );
            }
            Pedal::CC_RESET_ALL_CONTROLLERS => {
                self.handle_sostenuto(channel, PedalAction::Released);
                self.soft_pedal[channel.as_usize()] = false;
                self.synth.process_midi_message(
                    i32::from(channel.as_u8()),
                    0xB0,
                    i32::from(cc),
                    i32::from(val),
                );
            }
            _ => {
                self.synth.process_midi_message(
                    i32::from(channel.as_u8()),
                    0xB0,
                    i32::from(cc),
                    i32::from(val),
                );
            }
        }
    }

    fn program_change(&mut self, channel: Channel, program: Program) {
        self.synth.process_midi_message(
            i32::from(channel.as_u8()),
            0xC0,
            i32::from(program.as_u8() & 0x7F),
            0,
        );
    }

    fn pitch_bend(&mut self, channel: Channel, value: PitchBend) {
        let (lsb, msb) = value.to_lsb_msb();
        self.synth.process_midi_message(
            i32::from(channel.as_u8()),
            0xE0,
            i32::from(lsb & 0x7F),
            i32::from(msb & 0x7F),
        );
    }

    fn note_off_all(&mut self, mode: ReleaseMode) {
        self.clear_all_pedal_emulation();
        let immediate = matches!(mode, ReleaseMode::Immediate);
        self.synth.note_off_all(immediate);
    }

    fn render(&mut self, out: &mut [f32], frames: usize) {
        let safe_frames = frames.min(out.len() / 2);
        let chunk_cap = self.scratch_l.len();
        let mut rendered = 0;

        while rendered < safe_frames {
            let n = (safe_frames - rendered).min(chunk_cap);
            let left = &mut self.scratch_l[..n];
            let right = &mut self.scratch_r[..n];
            self.synth.render(left, right);

            let out_slice = &mut out[rendered * 2..(rendered + n) * 2];
            for ((pair, &ls), &rs) in out_slice
                .as_chunks_mut::<2>()
                .0
                .iter_mut()
                .zip(left.iter())
                .zip(right.iter())
            {
                pair[0] = ls;
                pair[1] = rs;
            }
            rendered += n;
        }
    }

    fn reset(&mut self) {
        self.clear_all_pedal_emulation();
        self.synth.reset();
    }
}

/// Builds a minimal, spec-compliant in-memory SoundFont 2 (`.sf2`) for
/// deterministic headless tests and RT allocation verification without
/// committing external `.sf2` binaries to Git (`ADR 0011`).
#[doc(hidden)]
pub fn build_synthetic_test_sf2() -> Vec<u8> {
    fn chunk(id: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(8 + payload.len() + (payload.len() & 1));
        out.extend_from_slice(id);
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(payload);
        if payload.len() % 2 == 1 {
            out.push(0);
        }
        out
    }

    fn list(kind: &[u8; 4], children: &[Vec<u8>]) -> Vec<u8> {
        let mut payload = Vec::new();
        payload.extend_from_slice(kind);
        for c in children {
            payload.extend_from_slice(c);
        }
        chunk(b"LIST", &payload)
    }

    fn fixed_str(s: &str, len: usize) -> Vec<u8> {
        let mut buf = vec![0_u8; len];
        let bytes = s.as_bytes();
        let n = bytes.len().min(len.saturating_sub(1));
        buf[..n].copy_from_slice(&bytes[..n]);
        buf
    }

    // INFO
    let ifil = chunk(b"ifil", &[2, 0, 1, 0]);
    let isng = chunk(b"isng", b"EMU8000\0");
    let inam = chunk(b"INAM", b"SyntheticTestSF2\0\0");
    let info = list(b"INFO", &[ifil, isng, inam]);

    // sdta: 2048 samples of a 440 Hz sine wave at 44100 Hz + 46 zero guard samples (SF2 spec)
    let sample_count: u32 = 2048;
    let guard_samples: u32 = 46;
    let mut smpl_bytes = Vec::with_capacity(((sample_count + guard_samples) as usize) * 2);
    for i in 0..sample_count {
        let phase = 2.0 * std::f32::consts::PI * 440.0 * (i as f32) / 44_100.0;
        let sample = (phase.sin() * 16_000.0) as i16;
        smpl_bytes.extend_from_slice(&sample.to_le_bytes());
    }
    smpl_bytes.resize(((sample_count + guard_samples) as usize) * 2, 0);
    let sdta = list(b"sdta", &[chunk(b"smpl", &smpl_bytes)]);

    // pdta: Piano (0:0), Violin (0:40), Standard Drums (128:0) + EOP
    let mut phdr = Vec::new();
    for (name, preset, bank, bag_ndx) in [
        ("Piano", 0_u16, 0_u16, 0_u16),
        ("Violin", 40_u16, 0_u16, 1_u16),
        ("Drums", 0_u16, 128_u16, 2_u16),
        ("EOP", 0_u16, 0_u16, 3_u16),
    ] {
        phdr.extend_from_slice(&fixed_str(name, 20));
        phdr.extend_from_slice(&preset.to_le_bytes());
        phdr.extend_from_slice(&bank.to_le_bytes());
        phdr.extend_from_slice(&bag_ndx.to_le_bytes());
        phdr.extend_from_slice(&0_u32.to_le_bytes()); // library
        phdr.extend_from_slice(&0_u32.to_le_bytes()); // genre
        phdr.extend_from_slice(&0_u32.to_le_bytes()); // morphology
    }

    let mut pbag = Vec::new();
    for gen_ndx in 0_u16..4_u16 {
        pbag.extend_from_slice(&gen_ndx.to_le_bytes());
        pbag.extend_from_slice(&0_u16.to_le_bytes());
    }
    let pmod = vec![0_u8; 10];
    let mut pgen = Vec::new();
    for _ in 0..3 {
        pgen.extend_from_slice(&41_u16.to_le_bytes()); // Instrument generator
        pgen.extend_from_slice(&0_u16.to_le_bytes());
    }
    pgen.extend_from_slice(&[0_u8; 4]); // terminal sentinel

    let mut inst = Vec::new();
    inst.extend_from_slice(&fixed_str("SineInst", 20));
    inst.extend_from_slice(&0_u16.to_le_bytes());
    inst.extend_from_slice(&fixed_str("EOI", 20));
    inst.extend_from_slice(&1_u16.to_le_bytes());

    let mut ibag = Vec::new();
    ibag.extend_from_slice(&0_u16.to_le_bytes());
    ibag.extend_from_slice(&0_u16.to_le_bytes());
    ibag.extend_from_slice(&2_u16.to_le_bytes());
    ibag.extend_from_slice(&0_u16.to_le_bytes());
    let imod = vec![0_u8; 10];

    let mut igen = Vec::new();
    // SampleModes = 1 (LoopContinuously)
    igen.extend_from_slice(&54_u16.to_le_bytes());
    igen.extend_from_slice(&1_u16.to_le_bytes());
    // SampleID = 0
    igen.extend_from_slice(&53_u16.to_le_bytes());
    igen.extend_from_slice(&0_u16.to_le_bytes());
    // Sentinel
    igen.extend_from_slice(&[0_u8; 4]);

    let mut shdr = Vec::new();
    shdr.extend_from_slice(&fixed_str("Sine440", 20));
    shdr.extend_from_slice(&0_u32.to_le_bytes()); // start
    shdr.extend_from_slice(&sample_count.to_le_bytes()); // end
    shdr.extend_from_slice(&0_u32.to_le_bytes()); // start_loop
    shdr.extend_from_slice(&(sample_count - 1).to_le_bytes()); // end_loop
    shdr.extend_from_slice(&44_100_u32.to_le_bytes()); // sample_rate
    shdr.push(69); // original_pitch (A4)
    shdr.push(0); // pitch_correction
    shdr.extend_from_slice(&0_u16.to_le_bytes()); // sample_link
    shdr.extend_from_slice(&1_u16.to_le_bytes()); // MonoSample
    // EOS terminal record (46 bytes)
    shdr.extend_from_slice(&fixed_str("EOS", 20));
    shdr.extend_from_slice(&[0_u8; 26]);

    let pdta = list(
        b"pdta",
        &[
            chunk(b"phdr", &phdr),
            chunk(b"pbag", &pbag),
            chunk(b"pmod", &pmod),
            chunk(b"pgen", &pgen),
            chunk(b"inst", &inst),
            chunk(b"ibag", &ibag),
            chunk(b"imod", &imod),
            chunk(b"igen", &igen),
            chunk(b"shdr", &shdr),
        ],
    );

    let mut body = Vec::new();
    body.extend_from_slice(b"sfbk");
    body.extend_from_slice(&info);
    body.extend_from_slice(&sdta);
    body.extend_from_slice(&pdta);

    chunk(b"RIFF", &body)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    fn synthetic_engine() -> RustySynthEngine {
        let bytes = build_synthetic_test_sf2();
        let mut cursor = Cursor::new(bytes);
        let sf = Arc::new(SoundFont::new(&mut cursor).expect("synthetic sf2 must load"));
        RustySynthEngine::from_soundfont(sf, RustySynthConfig::new(48_000))
            .expect("synthesizer init")
    }

    fn rms(interleaved: &[f32]) -> f32 {
        if interleaved.is_empty() {
            return 0.0;
        }
        let sum_sq: f32 = interleaved.iter().map(|s| s * s).sum();
        (sum_sq / interleaved.len() as f32).sqrt()
    }

    #[test]
    fn renders_audio_for_note_on_and_silences_on_immediate_stop() {
        let mut engine = synthetic_engine();
        assert_eq!(engine.sample_rate(), 48_000);
        assert_eq!(engine.maximum_polyphony(), 128);

        let ch0 = Channel::new(0).expect("valid");
        let a4 = Note::new(69).expect("valid");
        let vel = Velocity::new(100).expect("valid");

        // Silence before note_on.
        let mut buf = vec![0.0_f32; 512 * 2];
        engine.render(&mut buf, 512);
        assert_eq!(rms(&buf), 0.0);

        // Audible waveform after note_on across variable odd chunk sizes.
        engine.note_on(ch0, a4, vel);
        let mut odd_buf = vec![0.0_f32; 333 * 2];
        engine.render(&mut odd_buf, 333);
        assert!(
            rms(&odd_buf) > 0.01,
            "expected audible output, got rms={}",
            rms(&odd_buf)
        );

        // Immediate stop + reset yields silence.
        engine.note_off_all(ReleaseMode::Immediate);
        engine.reset();
        engine.render(&mut buf, 512);
        assert_eq!(rms(&buf), 0.0);
    }

    #[test]
    fn supports_sostenuto_cc66_emulation_and_soft_cc67_scaling() {
        let mut engine = synthetic_engine();
        let ch0 = Channel::new(0).expect("valid");
        let c3 = Note::new(48).expect("valid");
        let c4 = Note::new(60).expect("valid");
        let vel = Velocity::new(100).expect("valid");

        // Hold C3, engage CC66 sostenuto, release C3 -> C3 MUST keep sounding.
        engine.note_on(ch0, c3, vel);
        engine.control_change(ch0, Pedal::CC_SOSTENUTO, ControlValue::new(127).expect("v"));
        engine.note_off(ch0, c3);

        // Render several blocks to let any natural release expire if CC66 failed.
        let mut buf = vec![0.0_f32; 1024 * 2];
        for _ in 0..8 {
            engine.render(&mut buf, 1024);
        }
        assert!(
            rms(&buf) > 0.005,
            "sostenuto must keep captured note sounding"
        );

        // Release CC66 -> captured note releases.
        engine.control_change(ch0, Pedal::CC_SOSTENUTO, ControlValue::new(0).expect("v"));
        engine.note_off_all(ReleaseMode::Immediate);
        engine.reset();

        // Compare normal vs CC67 soft pedal amplitude on C4.
        engine.note_on(ch0, c4, vel);
        let mut loud = vec![0.0_f32; 512 * 2];
        engine.render(&mut loud, 512);
        let loud_rms = rms(&loud);

        engine.reset();
        engine.control_change(ch0, Pedal::CC_SOFT, ControlValue::new(127).expect("v"));
        engine.note_on(ch0, c4, vel);
        let mut soft = vec![0.0_f32; 512 * 2];
        engine.render(&mut soft, 512);
        let soft_rms = rms(&soft);

        assert!(
            soft_rms < loud_rms && soft_rms > 0.0,
            "expected soft_rms ({soft_rms}) < loud_rms ({loud_rms})"
        );
    }

    #[test]
    fn handles_gm1_programs_pitch_bend_percussion_channel_and_ignores_bank_select() {
        let mut engine = synthetic_engine();
        let ch0 = Channel::new(0).expect("valid");
        let ch9 = Channel::PERCUSSION;
        let note = Note::new(60).expect("valid");
        let vel = Velocity::new(90).expect("valid");

        // R2-Q4: BankSelect CC0/CC32 is ignored so Bank 0 / Ch 9 Bank 128 stay intact.
        engine.control_change(
            ch0,
            Pedal::CC_BANK_SELECT_MSB,
            ControlValue::new(5).expect("v"),
        );
        engine.control_change(
            ch0,
            Pedal::CC_BANK_SELECT_LSB,
            ControlValue::new(2).expect("v"),
        );
        engine.program_change(ch0, Program::new(40).expect("valid"));
        engine.pitch_bend(ch0, PitchBend::new(12_000).expect("valid"));
        engine.note_on(ch0, note, vel);

        let mut buf = vec![0.0_f32; 512 * 2];
        engine.render(&mut buf, 512);
        assert!(rms(&buf) > 0.005);

        // Channel 9 percussion (Bank 128) sounds cleanly.
        engine.reset();
        engine.note_on(ch9, Note::new(36).expect("valid"), vel);
        engine.render(&mut buf, 512);
        assert!(rms(&buf) > 0.005);
    }
}
