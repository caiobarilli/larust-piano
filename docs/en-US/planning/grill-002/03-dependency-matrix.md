> **Language:** [Français](../../../fr/planning/grill-002/03-dependency-matrix.md) · [Português (BR)](../../../pt-BR/planning/grill-002/03-dependency-matrix.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-002/03-dependency-matrix.md)

# GRILL 002 — Dependency Matrix (Official Verification 2026-12-04)

Sources: crates.io/GitHub/vendor sites, via Dependency Matrix Engineer. UNVERIFIED items are marked — do not treat them as facts.

| # | Dependency | Version | License | Maturity | Risk | Notes |
|---|---|---|---|---|---|---|
| 1 | midir | 0.11.2 (2026-11-25) | MIT | High (since 2015, active) | Low | WinMM/WinRT/CoreMIDI/ALSA/JACK/WebMIDI; Android: UNVERIFIED |
| 2 | cpal | 0.18.2 (2026-08-16) | Apache-2.0 | High (RustAudio) | Low | Optional ASIO requires Steinberg SDK; Android via oboe |
| 3 | wgpu | 30.0.2 (2026-11-12) | MIT OR Apache-2.0 | High (~2–3 month churn) | Medium | Over-engineering for simple 2D; MSRV 1.87 |
| 4 | rust-sdl2 | 0.39.0 (2026-11-18) | MIT (bindings); SDL2 zlib | High | Low | `bundled` requires CMake/Ninja on Windows |
| 5 | egui | 0.38.0 (2026-12-01) | MIT OR Apache-2.0 | High (breaking changes across minors) | Low | eframe covers window+render (glow/wgpu) |
| 6 | oxisynth | 0.1.0 (2025-05-25) | **LGPL-2.1** | Low-medium (0.1.x, single maintainer; used by Neothesia/xsynth) | Medium-high | Static LGPL requires source+relink; T5 (FluidSynth derivative work) UNRESOLVED in code |
| 7 | FluidSynth | 2.5.2 / stable series 2.4.8 | LGPL-2.1-or-later | Very high | Low with dynamic linking | Via DLL: permitted even in a closed product (credit LGPL + allow replacement) |
| 8 | TinySoundFont | unversioned | MIT | Medium | Low (technical) | No built-in reverb/chorus; simplified DSP → **ELIMINATED on quality** |
| 9 | windows-rs | 0.62.2 | MIT OR Apache-2.0 | High (Microsoft) | Low | WinRT MIDI 1.0 OK; **new MIDI Services (Midi2): NO crate today** |
| 10 | BASS/BASSMIDI | 2.4.16 | Proprietary | High (closed) | High for commercial future | Free confirmed ONLY for non-commercial use; pricing UNVERIFIED (vendor form) |
| 11 | serde / serde_json | serde 1.x | MIT OR Apache-2.0 | High | Low | Versioned HTTP JSON contract |
| 12 | FluidR3_GM.sf2 (bundling candidate) | — | **UNVERIFIED** | — | — | Mandatory check before bundling (D9) |

## Recommended Combinations
- **MIDI**: midir (MIT) with WinMM in v1. **Output**: cpal (Apache-2.0). **Render**: egui/eframe (MIT/Apache). **Synth**: FluidSynth-DLL (LGPL, dynamic linking) behind `trait SynthEngine`; oxisynth = M2 experiment gated on T5. **Contract**: serde_json.
- Alternative all-permissive combination (if the Maintainer vetoes LGPL): TinySoundFont — **discarded on quality in this round**; only custom synthesis would remain (high cost) — XXX decision.

## Pending Verifications
1. T5: inspect the oxisynth repo (FluidSynth derivation + completeness).
2. License of the SF2 to bundle (D9).
3. midir-Android (D6/mobile).
4. BASS pricing (relevant only if the strategic veto is reconsidered).
