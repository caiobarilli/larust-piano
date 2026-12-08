> **Language:** [Français](../../../fr/planning/grill-002/05-testing-strategy.md) · [Português (BR)](../../../pt-BR/planning/grill-002/05-testing-strategy.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-002/05-testing-strategy.md)

# GRILL 002 — Testing Strategy

Principle (inherited from the GRILL 001 critique): testability comes from design — injectable Clock, MIDI loopback, headless synth, scene as data.

## Layers
1. **Unit (CI)**: `rp-core` — note/pedal state machine (sustained CC64, note-off vs pedal), evaluator with fixed MIDI fixtures → expected facts (assert); fake `Clock` trait (controlled time); temporal scene culling (pure data).
2. **Integration (CI)**: scripted MIDI loopback → event→state→evaluator pipeline without audio; headless/null synth (app runs without audio — Synthesia C13 concept); HTTP contract with Laravel tested using versioned sample JSON.
3. **Visual smoke (optional CI)**: `rp-render` produces the scene → deterministic snapshot of the scene DESCRIPTION (not pixels — egui is not snapshottable; hence the separation).
4. **Physical bench (Maintainer's machine only)**: real MPK (midi-in→event→sound), `timeBeginPeriod` A/B (D13), latency calibration (M0), dense render benchmark (M3).

## Rules
- No CI test depends on a physical device, real audio, or external network.
- Reference MIDI cases are versioned in the repo (fixtures, not recorded from Synthesia).
- The evaluator is the anchor of the learning engine: its cases define the proposed grading criteria (note accuracy, timing, sustain) — Maintainer review before M4.
