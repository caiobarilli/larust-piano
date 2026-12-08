> **Language:** [Français](../../../fr/planning/grill-002/02-proposed-architecture.md) · [Português (BR)](../../../pt-BR/planning/grill-002/02-proposed-architecture.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-002/02-proposed-architecture.md)

# GRILL 002 — Proposed Architecture

Premises: PHP outside the application (Laravel = separate web platform in its own process); independent implementation; simplicity; future mobile gated (not an active premise).

## Rust Workspace (native desktop app, single binary)

| Crate | Responsibility | Linked Decisions |
|---|---|---|
| `rp-core` | `MidiEvent` + note/pedal state machine (CC64/66/67) + `evaluator` (expected×actual → facts) + **`Clock` trait** (QPC-style drives; stream position only corrects) | D10, D11; Synthesia doc 07 gap 3 = our explicit choice |
| `rp-midi` | **`MidiBackend` trait** (enumerate/open_in/open_out/send/close) + midir-WinMM backend + scripted loopback (testing) | D4, D6 |
| `rp-synth` | **`SynthEngine` trait** (init/version, load SF2, feed events, render block, headless/null) + FluidSynth-DLL (dynamic linking) + headless null (fail-fast, C13 concept) | D3, D9, D13 |
| `rp-render` | Scene DESCRIBED as data (layers: background→notes→keyboard→labels) + temporal culling + batching → consumed by egui; offscreen-testable | D2, D7; renderer elimination criteria written before M3 |
| `rp-app` | egui/eframe window, local config, glue, M0–M5 | D2 |

## Laravel Platform (separate process)
- Song catalog (MIDI import; MusicXML in phase 2), profiles, progress — authoritative source of truth in SQL.
- Contract with the app: **2 versioned HTTP JSON endpoints** (`v` field): GET catalog/profiles; POST session facts (idempotent, dedup by `session_id`, at end of practice). No per-note ticks over the network.
- **Offline**: local APPEND-ONLY queue of raw facts + sync when online. NO read cache and NO SQLite as a second source of truth (DA 2 X5/X6 cut — simplicity).

## Core Flows
1. Device (MPK, WinMM via midir) → `MidiEvent` → note/pedal state → `evaluator`/`synth-out` (FluidSynth) → cpal (output) — all inside the Rust process, separate threads per domain (audio/render/MIDI), lock-free SPSC queue between MIDI and audio.
2. Render: `Clock` → scene (temporal window culling) → egui paints → backend VSync with timer fallback.
3. End of session: facts → POST Laravel (online) or local queue (offline) → progress/web views.

## Persistence
- Authoritative: Laravel+SQL (catalog, profiles, progress).
- App: local config (device, preferences, SF2 override path) + append-only offline queue.

## Security (public portfolio)
- No embedded credentials; no telemetry; catalog downloads over HTTPS from our own domain; no activation mechanism (non-commercial); app updates: out of v1 (manual install). `Session/ID` generated in the app; no personal data beyond the user-chosen profile alias.

## Testability
- Fake `Clock` in CI; scripted MIDI loopback; headless (null) synth; scene described as data → offscreen assertions; evaluator with fixed MIDI fixtures (including sustained CC64 pedal — addressing critique A5).
- CI touches neither the MPK nor latency Docker runs — those stay on the Maintainer's machine (08).
