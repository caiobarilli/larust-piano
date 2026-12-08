> **Language:** [Français](../../../fr/planning/grill-002/08-development-roadmap.md) · [Português (BR)](../../../pt-BR/planning/grill-002/08-development-roadmap.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-002/08-development-roadmap.md)

# GRILL 002 — Incremental v1 Roadmap

Each milestone ends functional and testable. No implementation before Maintainer approval (09).

## M0 — Test Bench & Foundation
- `Clock` trait (monotonic QPC) + test with fake clock in CI.
- Real MPK MIDI-in (midir/WinMM) → event log in console.
- **MPK latency calibration + `timeBeginPeriod` A/B (D13)** — first physical bench.
- Exit criteria: MPK events appear with QPC timestamps; D10 hypotheses recalibrated with MEASURED numbers.

## M1 — On-Screen Keyboard
- egui window; rendered keyboard; keys light up on MPK NoteOn/Off (no audio).
- Scene as data (`rp-render`) already separated from painting.
- Exit criteria: pressing a key on the MPK highlights the right key in <1 frame.

## M2 — Sound (Synth Engine)
- `trait SynthEngine` + FluidSynth-DLL (dynamic linking) + bundled SF2 (license verified — R3) + headless/null.
- Playing a note on the MPK sounds through the cpal buffer; fail-fast with clear message if DLL/SF2 fails to load (C13 concept).
- Exit criteria: e2e p99 measured (not aspirational) and logged in `docs/planning/benchmarks/`.
- *Optional experiment*: oxisynth behind the trait — ONLY after T5 verification.

## M3 — Falling Notes
- Simple sequencer (MIDI file → events scheduled by `Clock`) + FallingNotes scene (temporal culling) + musical clock; dense render measured.
- **Renderer elimination criteria (written before M3)**: if the chosen painter cannot sustain 60 fps under the target load, swap ONLY the painting layer (`rp-render` stays data).
- Exit criteria: song plays with falling notes synchronized to audio (correction, not driving — T2).

## M4 — Melody Mode + Evaluator
- Pausable clock (wait-for-note); evaluator (expected×actual, with pedal state) → facts (rhythm, melody, total).
- "Fastest pianist" and "virtual orchestra" benchmarks (bench A).
- Exit criteria: practice session produces accurate facts against reference fixtures.

## M5 — Laravel Platform
- Catalog + profiles; idempotent facts POST; web progress views; append-only offline queue.
- Deployment via Terraform (independent infra pipeline).
- Exit criteria: practice offline → facts sync; progress visible on the web.

## Phase 2 (explicitly out of v1)
Sheet music/MusicXML, physical lighted keyboard, user soundfonts with UI, WinRT/WinMIDI2 backend, app networking/store, fine-grained statistics (full C16), mobile (after midir-Android verification).
