> **Language:** [Français](../../../fr/planning/grill-001/02-audio.md) · [Português (BR)](../../../pt-BR/planning/grill-001/02-audio.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-001/02-audio.md)

# GRILL 001 — Audio Engineer (proposals)

Status: proposal (not a decision). Evidence: docs 02, 04, 05, 08, 00.

## Proposals
1. **Musical engine in 3 decoupled modules**: (a) timestamped MIDI event queue; (b) SF2/SF3 soundfont-oriented synthesizer; (c) output backend with buffer callback. Mirrors Synthesia's evidenced model (`BASS_MIDI_StreamCreate` + `StreamEvents`/`StreamEvent` — event-driven synthesis, not file-based).
2. **Selection criteria before choosing libraries** (decision = Maintainer): license (commercial? GPL?), stable callback latency, Win/Mac/Linux portability, Rust maturity, maintenance cost.
   - Candidates by characteristic (no decision): **oxisynth** (Rust fork of FluidSynth), **FluidSynth via FFI** (LGPL), **TinySoundFont** (C, MIT, via FFI), custom synthesis; output: **CPAL** (WASAPI/CoreAudio/ALSA/ASIO) or direct WASAPI.
   - **BASS+BASSMIDI via FFI** = Synthesia replica, but paid commercial license (doc 00) — probable veto if commercial.
3. **Built-in synth with graceful degradation** (lesson C13): versioned init → failure ⇒ app continues without internal audio (external MIDI keeps working), equivalent message; explicit version gate (Synthesia rejects BASSMIDI ≤2.4.14); cascading fallback with per-stage messages (library failed to load / missing symbol / wrong version).
4. **Clock**: single shared monotonic clock (Rust `Instant` = QPC on Windows); events injected by stream position; `timeBeginPeriod` potentially unnecessary if scheduling lives in the audio callback thread (hypothesis).
5. **Initial numerical targets** (proposals, to be calibrated): note→sound ≤10 ms (output buffer ~5–10 ms); callback jitter <1 ms; polyphony ≥128 voices (hypothesis); render/UI on a separate thread from audio (Synthesia pattern doc 05).

## Evidence
- Event-driven synthesis + SF2/SF3 + `FontInitUser` (customizable soundfont): doc 02.
- Degradation + version gate: doc 08/C13 (`MidiComm_bass` strings).
- Shared QPC / `timeBeginPeriod` / thread priority: docs 04–05 (capability confirmed; semantics not observed).

## Risks
- BASS is the only synthesis engine with "complete evidence"; Rust candidates will behave differently (hypothesis).
- Latency ≤10 ms may require an exclusive backend (WASAPI) — conflict with other apps.
- TinySoundFont synthesis quality may be lower than FluidSynth/BASSMIDI (hypothesis).

## Questions for the Maintainer
1. Will the product be commercial? (rules out/allows BASS and constrains all licenses)
2. Are user soundfonts a requirement, or does the app embed its own soundfont?
3. Target latency: 10 ms or lower (requires exclusive backend on Windows)?
