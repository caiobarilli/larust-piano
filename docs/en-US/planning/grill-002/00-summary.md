> **Language:** [Français](../../../fr/planning/grill-002/00-summary.md) · [Português (BR)](../../../pt-BR/planning/grill-002/00-summary.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-002/00-summary.md)

# GRILL 002 — Consolidated Summary

Date: 2026-12-04 | Coordinator: OpenCode — GLM-5.3 Flash | Subagents: 100% `opencode-go/glm-5.3-flash` (verified guarantee; no fallback).

## Participants
Dependency Matrix Engineer (official verification on crates.io/GitHub/vendor sites), Software Architect + Graphics Engineer (unified), Performance Engineer (round 1), and Devil's Advocate (round 2, final critique). Basis: `docs/research/synthesia/` (RECONs 001–009) + `docs/planning/grill-001/` (proposals NOT treated as approved).

## Maintainer Premises (binding)
Laravel+Rust as the core stack; **PHP is not part of the desktop application** (Laravel = separate web platform in its own process; PHP only in comparative benchmarks); Synthesia = technical reference; independent original implementation; professional portfolio (non-commercial for now); Terraform + independent pipelines (app × infra); possible future mobile support; real AKAI MPK Mini Mk II; simplicity.

## Consolidated Recommendations D1–D14 (NONE approved — see 09-maintainer-approval.md)

| D# | Decision | Single Recommendation | Status |
|---|---|---|---|
| D1 | Commercial? | Non-commercial portfolio (premise). BASS is legally free for non-commercial use (confirmed on vendor site), but a STRATEGIC veto is recommended (closed binary, locks future commercialization, replicates Synthesia's engine) | Recommendation; strategy = XXX Maintainer |
| D2 | Game UI | **Native Rust window** (egui/eframe); Laravel outside the hot loop; web for catalog/profiles/progress | Recommended |
| D3 | Synth engine | **FluidSynth 2.4.8 via DLL + dynamic linking** (LGPL-2.1 confirmed, mature, high quality). oxisynth = M2 experiment behind a trait, ONLY after verifying T5 (derivative work) in the repo. TinySoundFont ELIMINATED (no reverb/chorus = audible flaw). BASS = strategic veto (see D1) | Recommended (central divergence resolved by DA 2) |
| D4 | MIDI backend | **midir 0.11.2 (MIT), WinMM backend in v1**; WinRT via feature later; new MIDI Services (Midi2) have NO crate today — do not use | Recommended |
| D5 | Test bench | Latency: bare-metal Windows + real MPK (human participation). Docker 4/6 GB: throughput/memory only | Recommended |
| D6 | Platforms | Windows-only v1; portability strictly via traits (MidiBackend, SynthEngine, Clock, scene); verify midir-Android BEFORE any decision citing mobile | Recommended |
| D7 | Labels/sheet music | Note labels in v1 (text is native in egui); sheet music = phase 2 | Recommended |
| D8 | Lighted keyboard | Phase 2 (midiOut to hardware); v1 = on-screen key highlighting | Recommended |
| D9 | Soundfont | 1 bundled SF2 + config override. **Verify the chosen SF2 license before bundling** (FluidR3_GM: license to be confirmed — UNVERIFIED in this round) | Recommended with pending check |
| D10 | Latency | Componentized e2e budget: MIDI-in→event ≤1 ms; scheduling→synth ≤1 ms; buffer ≤8 ms ⇒ nominal ≤10 ms, p99 ≤16 ms, ceiling 20 ms. **These are bench hypotheses (M0)**, not targets; calibrate the MPK's own latency first | Hypotheses to calibrate |
| D11 | v1 metrics | 3: rhythm, melody, total songs (C16 schema informs the model; fine-grained stats in phase 2) | Recommended |
| D12 | Pipe PoC | **CANCELED** (D2=native eliminates the 2nd process from the hot path). Laravel↔Rust contract reduced to 2 versioned HTTP JSON endpoints: (1) fetch catalog/profiles, (2) upload session facts at end of practice (idempotent, dedup by session_id) | Resolved |
| D13 | timeBeginPeriod | Paired A/B (60 s ON vs OFF, same machine/load); discard only if delta <10% of variance (evidence C9: Synthesia uses it) | Approvable protocol |
| D14 | Minimum hardware | **XXX** (personal Maintainer info; affects calibration only, not architecture) | XXX |

## Proposed Architecture (summary — details in 02)
Rust workspace: `rp-core` (MidiEvent + note/pedal state + evaluator + Clock trait), `rp-midi` (MidiBackend trait + midir + loopback), `rp-synth` (SynthEngine trait + FluidSynth-DLL + headless/null), `rp-render` (scene described as data → offscreen-testable; egui only paints), `rp-app` (window). Laravel: catalog, profiles, progress (authoritative SQL source of truth). Offline: local APPEND-ONLY queue of raw facts + sync when online (NO read cache, NO second source of truth — cut by DA 2).

## Round Divergences (resolved by consensus)
- **X1 (central)**: oxisynth vs TinySoundFont vs FluidSynth — resolved: FluidSynth-DLL, with oxisynth gated on T5 and TinySoundFont eliminated.
- X7: dismissing BASS based on unverified pricing — reclassified: legally OK for non-commercial v1, strategic (not legal) veto. Final decision: XXX.
- X5/X6: local-first cut during critique.

## Roadmap (summary — details in 08)
M0 (MPK + Clock on bare metal, calibration) → M1 (on-screen keyboard) → M2 (FluidSynth+SF2 produces sound) → M3 (falling notes; **renderer elimination criteria written beforehand**) → M4 (melody + evaluator) → M5 (Laravel: catalog + facts + progress).

## Global Consumption
MCP REA calls: 0. Subagents: 4 (all GLM-5.3 Flash). Official webfetch/websearch: performed by subagents (dependency matrix). Time: ~45 min out of 60. Tokens: not internally measurable.

Documents: 00-summary.md, 01-technical-decisions.md, 02-proposed-architecture.md, 03-dependency-matrix.md, 04-risk-register.md, 05-testing-strategy.md, 06-benchmark-strategy.md, 07-infrastructure.md, 08-development-roadmap.md, 09-maintainer-approval.md.
Subagents investigate and debate. The coordinator consolidates. The Maintainer approves. STOP.
— OpenCode — GLM-5.3 Flash
