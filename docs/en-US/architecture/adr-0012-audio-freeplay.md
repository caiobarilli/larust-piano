> **Language:** [Français](../../fr/architecture/adr-0012-audio-freeplay.md) · [Português (BR)](../../pt-BR/architecture/adr-0012-audio-freeplay.md) · **English (US)** · [繁體中文](../../zh-TW/architecture/adr-0012-audio-freeplay.md)

# ADR 0012 — Real-Time Audio Engine Robustness and Freeplay Experience (GRILL 005)

- **Canonical reference:** [`.ai/adr/0012-robustesse-moteur-audio-et-freeplay-grill-005.md`](../../../.ai/adr/0012-robustesse-moteur-audio-et-freeplay-grill-005.md)
- **Status:** Approved (GRILL 005 — Decisions 1 through 6, incremental execution under individual authorization)
- **Date:** 2026-12-08
- **Decision maker:** Maintainer
- **Audit:** AGY (Gemini 4 Neon Medium); two adversarial rounds with **Fourier — L'Ingénieur du Son** and **Pascal — L'Architecte du Système** (`gemini-4-hydrogen-medium`)
- **Preserved prior ADRs:** [ADR 0003](../../../.ai/adr/0003-motor-musical-m0-r01.md), [ADR 0005](../../../.ai/adr/0005-midi-fisico-e-calibracao-m0-r02.md), [ADR 0006](../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md), [ADR 0007](../../../.ai/adr/0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md), [ADR 0008](../../../.ai/adr/0008-synth-engine-e-ring-spsc-m2-r05.md), [ADR 0011](../../../.ai/adr/0011-arquitetura-sintese-rustysynth-e-soundfonts-sf2.md).

---

## 1. Context and Native Windows Observations

The first practical validation on **native Windows** with the **AKAI MPK Mini** and **MuseScore General** SoundFont (verified SHA-256) confirmed audio output while exposing six issues: (1) noticeable latency, (2) very low perceived volume, (3) unsatisfactory keyboard velocity sensitivity, (4) Freeplay refuses to open without a connected MIDI device, (5) virtual keys produce no sound when clicked with the mouse, (6) insufficient visual feedback for key strike intensity.

The development bench uses the **AKAI MPK Mini**; the **88-key Casio** is reserved for final validation; **native Windows** remains the reference for physical latency measurements.

---

## 2. Proven Facts, Hypotheses, and GRILL 005 Contributions

### 2.1 Proven Facts in Code and Pinned Dependencies

- **MIDI Path and WASAPI:**
  - `rp_freeplay.rs:117-131` polls with `thread::sleep(500 µs)` after an intermediate `mpsc::sync_channel` (`midir_backend.rs:84-94`, `inbound.rs:115`).
  - `cpal 0.17.3` (`wasapi/device.rs:705-712, 1230-1235`, audited by **Fourier** Round 1, confirmed by **Pascal** Round 2) initializes WASAPI shared mode v1 (`IAudioClient::Initialize`, `hnsPeriodicity = 0`), bounded by the Windows `DefaultDevicePeriod` floor (~10 ms). `BufferSize::Fixed` alone does not reduce that floor.
  - `cpal 0.17.3` (`Cargo.toml:145-147, 214-216`, audited by **Pascal** Round 2): `audio_thread_priority` pulls a dependency historically licensed under `MPL-2.0`, outside `engine/deny.toml`'s whitelist.
- **Internal Relative Attenuation in `rustysynth 1.3.8` (Fourier Round 1 audit):**
  - `master_volume = 0.5` (`-6.02 dB`), `channel_gain = (volume * expression)^2` (`-4.42 dB`), center pan `cos(π/4)` (`-3.01 dB`): **`-13.45 dB` fixed relative attenuation** before velocity and SoundFont, plus **`-11.91 dB`** relative attenuation at `velocity = 64` via `(v/127)^2` (`voice.rs:141`). *These are relative attenuations in dB, not measured absolute output levels in dBFS.*
  - `NON_AUDIBLE = 1.0e-3` (`-60 dB`, `soundfont_math.rs:11`, `voice.rs:194`) immediately kills very soft strikes (`v <= 4..8`).
  - **Fourier / Pascal** cross-check (Round 2): `BiQuadFilter` stops running when the volume envelope ends (`voice.rs:202`); persistent silence denormal risk concentrates in `Reverb`'s `AllPassFilter` (`reverb.rs:328-391`).
- **Confirmed Functional and Architectural Defects (Dossier + Pascal Round 1 audit):**
  - Immediate exit without MIDI (`rp_freeplay.rs:283-286`); missing mouse hit-testing (`rp_freeplay.rs:465-537`); `ActiveNotes([bool; 128])` instead of `PianoState` (`keyboard.rs:212-236`, `rp_freeplay.rs:486, 525`).
  - Silent loss of the real `SpscConsumer` on audio fallback (`rp_freeplay.rs:220-243`); `SPSC_CAPACITY = 512` instead of `2048` (`rp_freeplay.rs:24`); `switch_midi_port` blocking the UI via `join()` without `note_off_all` (`rp_freeplay.rs:388-407`); `EngineSwapSlots` calling `try_lock` on every callback and `mpsc::try_send` on RT (`output.rs:206-266, 375-377`); multichannel truncation when `frames > 4096` (`output.rs:388-403`); unconditional ~120 Hz repaint (`rp_freeplay.rs:540`).

### 2.2 Hypotheses Pending Empirical Measurement

1. Exact native Windows e2e latency breakdown (`midir -> SPSC -> WASAPI -> DAC`) and whether `<= 10 ms` nominal / `p99 <= 20 ms` is met after removing `sleep(500 µs)`.
2. Measured absolute levels (Peak dBFS, dBTP, RMS, LUFS) of `MuseScore_General.sf2` and `FluidR3_GM.sf2`.
3. Real velocity histogram of the AKAI MPK Mini (`N >= 100`), and later the 88-key Casio during final validation.
4. `CPU_silence / CPU_active` ratio over 10 s of post-note silence with reverb enabled.

### 2.3 Absorbed Knowledge from `georgi/dsp-for-vibecoders`

Selective adoption of [`georgi/dsp-for-vibecoders`](https://github.com/georgi/dsp-for-vibecoders) rules: explicit contracts and units (`dB` vs `dBFS` vs `dBTP` vs `LUFS`, Ch. 1); strict RT safety, dedicated virtual-keyboard SPSC and `AtomicU32` metering (Ch. 2); clean gain staging without naive aliased waveshapers (Ch. 3, 4, 7); per-sample smoothing `alpha = exp(-1/(tau*fs))` (Ch. 5); anti-Goodhart harness and `p50/p99/p99.9/max` tail latency (Ch. 11, 12); sub-blocking oversized buffers (Ch. 13); loudness-matched controlled listening (Ch. 14); Zone 1 / Zone 2 separation (Ch. 15).

---

## 3. Approved Decisions

1. **Incremental Sequence (individual approval required before each increment):**
   - **Increment 1:** Instrumentation and baseline diagnostics only (zero P0 functional fixes).
   - **Increment 2:** Freeplay independence, mouse interaction, direct MIDI path (`midir` -> `SpscProducer`), second SPSC ring + `[u8; 128]` anti-collision bitmask on the same channel, `PianoState`-driven visual feedback, event-driven repaint, and identified bug fixes.
   - **Increment 3:** Gain staging (smoothed `MasterGain` + metering), velocity curves (`VelocityCurve`), and sound quality.
   - **Increment 4:** Native Windows physical validation (AKAI MPK Mini then 88-key Casio) and evaluation of `ADR 0011` acceptance criteria.
2. **`MasterGain` and Limiter:** Adjustable per-sample smoothed `MasterGain` with peak and clipping measurement (`AtomicU32`). Limiter only upon empirical evidence; no lookahead without empirical justification and explicit approval.
3. **`VelocityCurve`:** `Neutral` default (true MIDI identity `0..=127`); configurable profiles including `Mini-Keys`; any minimum floor (against `NON_AUDIBLE`) must be explicit and separate from `Neutral`.
4. **Mouse Velocity:** Determined by vertical Y position within the key (soft top, strong bottom), with guaranteed `NoteOff` (glissando, pointer exit, focus loss).
5. **Preserved Restrictions:** `ADR 0011` and `ADR 0006 DEC-09` remain intact for WASAPI, `IAudioClient3`, `timeBeginPeriod`, `audio_thread_priority`, `rustysynth`, `cpal`, `unsafe_code = "forbid"`, and `engine/deny.toml`. M3/R07 not started.
6. **Mandatory Technical Caveats:**
   - An `AtomicBool` fast-path in `EngineSwapSlots` does not completely remove the mutex from the audio path: never declare it *lock-free* while `try_lock` exists in the callback.
   - Strictly distinguish relative attenuation (`dB`) from absolute output level (`dBFS`); never present estimates as completed measurements.
   - Keep proven facts, hypotheses, and decisions strictly separated.
