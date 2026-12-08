> **Language:** [Français](../../../fr/planning/grill-002/01-technical-decisions.md) · [Português (BR)](../../../pt-BR/planning/grill-002/01-technical-decisions.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-002/01-technical-decisions.md)

# GRILL 002 — Technical Decisions D1–D14 (Recommendations with Rationale)

Sources: official verification 2026-12-04 (crates.io/GitHub/vendor sites — 03-dependency-matrix.md), RECONs 001–009, GRILL 001/002 critiques. Nothing is unilaterally approved: approval lives in 09-maintainer-approval.md.

## D1 — Commercialization: non-commercial portfolio (premise)
- Legal consequence: BASS/BASSMIDI (un4seen) is **free for non-commercial use** (confirmed on the official site); however, it relies on a vendor form/license and is a closed binary.
- **STRATEGIC veto recommended** (not legal): a closed binary locks future commercialization; replicating Synthesia's engine contradicts the "independent original implementation" premise.
- Discarded alternative: using BASS because it is free — reason: closed-binary dependency + locked commercial future (early migration cost).
- XXX: if the Maintainer has a real intent to commercialize within the project horizon, record it here.

## D2 — Game UI: native Rust window (egui/eframe)
- Rationale: "PHP never in the hot path" only holds if the game stays OUTSIDE the web stack; a WebView would reintroduce a JS+HTTP bridge in the hot path (GRILL 001 T8); egui provides native text/DPI/font caching (making D7 cheap).
- Discarded alternative: WebView/web — reason: frame latency + formal protocol required (GRILL 001 analysis, critique 8).
- Laravel remains a separate web platform (catalog, profiles, progress).

## D3 — Synth engine: FluidSynth 2.4.8 via DLL, dynamic linking
- Verified: LGPL-2.1-or-later; stable series 2.4.8 (Aug 2025), 2.5.2 (Dec 2025); VERY HIGH maturity; dynamic linking allows use even in a closed product (obligations: credit LGPL, allow library replacement, distribute the DLL).
- **oxisynth**: inherited LGPL-2.1 (sign of FluidSynth derivative work), 0.1.0, single maintainer — insufficient maturity and unresolved legal risk (T5 open: nobody verified derivation in the codebase). Reclassified: M2 EXPERIMENT behind `trait SynthEngine`, gated on repo verification.
- **TinySoundFont**: MIT, but no built-in reverb/chorus and simplified DSP — audible quality failure for piano. ELIMINATED.
- BASS: see D1 (strategic veto).
- Discarded alternative: custom synthesis — reason: high cost, a portfolio project does not need to reinvent SF2 (simplicity).

## D4 — MIDI backend: midir 0.11.2 (MIT), WinMM in v1
- Verified: MIT; since 2015, ~642k downloads/year; winrt/WinMIDI2 features; covers WinMM/WinRT/CoreMIDI/ALSA/JACK/WebMIDI.
- Rationale: 1 crate covers Windows now and other OSes later; Synthesia maintains 3 backends (C6) — we maintain the trait and 1 backend.
- Discarded: custom WinMM binding (duplicates midir with no gain); new MIDI Services (Midi2) — NO crate exists today (verified); WinRT via feature as phase 2.

## D5 — Benchmark setup: dual bench
- Bare-metal Windows + real MPK: ALL latency targets (VM timer degradation skews p99; null audio does not measure e2e).
- Docker 4/6 GB: throughput/memory/load (catalog, API, queue) — never musical latency.
- Evidence: GRILL 001 critique item 3 + GRILL 002 Performance.

## D6 — Platforms: Windows-only v1
- Domain traits (MidiBackend, SynthEngine, Clock, scene) ensure reuse; **midir-Android UNVERIFIED** — a 1-afternoon verification is required before any decision citing mobile.
- Discarded: cross-platform v1 — cost without an audience (portfolio), mobile is a "possible future" (phantom premise until X4 is verified).

## D7 — Labels in v1; sheet music in phase 2
- egui gives labels for free (font cache — Synthesia lesson 10.9); sheet music requires a MusicXML parser (a full epic; Synthesia 10.8 itself admits not using the extra info).

## D8 — Lighted keyboard: phase 2
- v1: on-screen key highlighting; midiOut to hardware only in M5+ (the MPK is testable without it).

## D9 — Soundfont: 1 bundled SF2 + config override
- FluidR3_GM cited as candidate — **SF2 license UNVERIFIED**: mandatory check before bundling.
- User soundfonts: phase 2 (management UI = extra scope).

## D10 — Latency: componentized e2e budget (bench hypotheses)
- MIDI-in→event ≤1 ms | scheduling→synth ≤1 ms | buffer ≤8 ms ⇒ nominal ≤10 ms, p99 ≤16 ms (1 frame), ceiling 20 ms.
- Frame rendering runs on a parallel thread (does not compete with e2e).
- **These are hypotheses to calibrate in M0** — calibrate the MPK's own latency first (otherwise the controller's delay is blamed on the app). DA 2 recommendation adopted: renamed from "targets" to "bench hypotheses".

## D11 — v1 metrics: rhythm, melody, total songs
- C16 schema (Synthesia: statRhythm/statMelody/statTotalSongs/statFirstSong/statNotesHeld/statTotalNotes/statRecital) informs the model; v1 stores 3 and keeps the schema ready.

## D12 — Pipe PoC: CANCELED
- D2=native eliminates the 2nd process from the hot path. Laravel↔Rust contract = 2 versioned HTTP JSON endpoints: GET catalog/profiles; POST session facts (idempotent, dedup by session_id, at end of practice). Offline without catalog = practice mode with bundled SF2 (documented decision).

## D13 — timeBeginPeriod: paired A/B before discarding
- Evidence C9: Synthesia uses it. Protocol: 60 s ON vs OFF, same machine/load; metrics: wakeup jitter, MIDI callback jitter, e2e p99; discard only if delta <10% of variance.

## D14 — Minimum hardware: XXX
- Personal Maintainer info (current laptop). Affects calibration only, not architecture.
