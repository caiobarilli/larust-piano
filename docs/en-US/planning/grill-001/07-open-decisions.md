> **Language:** [Français](../../../fr/planning/grill-001/07-open-decisions.md) · [Português (BR)](../../../pt-BR/planning/grill-001/07-open-decisions.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-001/07-open-decisions.md)

# GRILL 001 — Open Decisions (for the Maintainer)

No definitive architectural decision was made in this session (constraint). Prioritized list.

## Blocking (must be decided before any implementation)

| # | Decision | Options | Table Recommendation | Resolution? |
|---|---|---|---|---|
| D1 | **Commercial product?** | commercial / non-commercial / undefined | defines licenses for ALL engines (BASS paid; FluidSynth LGPL; oxisynth LGPL?) | PENDING |
| D2 | **Game UI: native Rust window or web?** | native / web / hybrid | critique: if web, the "Rust facade" becomes a formal protocol — document it | PENDING (blocks Laravel↔Rust boundary) |
| D3 | **Synthesis engine** | BASS (FFI) / oxisynth / FluidSynth FFI / TinySoundFont / custom | BUT first: **verify oxisynth's actual license** (T5, legal risk) | PENDING (depends on D1) |
| D4 | **v1 MIDI backend** | WINMM / WinRT / cross-platform | critique arbitrated WINMM floor as consistent; Synthesia keeps 3 behind the trait | PENDING |
| D5 | **Benchmark testbench** | bare-metal Windows (latency) + Docker 4/6 GB (throughput/memory only) | post-critique consensus: latency is NOT measured in Docker | PENDING |

## Important (define v1 scope)

| # | Decision | Source Question |
|---|---|---|
| D6 | macOS/Linux in v1 scope? | MIDI Eng / Graphics |
| D7 | Labels/sheet music in MVP? | Graphics |
| D8 | Lighted keyboard (MIDI-out) in v1? | MIDI Eng (Synthesia has `MidiCommOutWindows`) |
| D9 | User soundfonts = requirement? Or embedded SF2? | Audio Eng |
| D10 | Target e2e latency: 10 ms or lower (exclusive backend)? | Audio/Perf |
| D11 | Profile metrics in v1 (3–4 proposed: rhythm/melody/total) | Architect (C16 informs schema) |
| D12 | Accept an IPC (pipe) PoC with measured latency before committing? | Architect/Perf |
| D13 | `timeBeginPeriod`: measure before discarding? | critique T6 (C9 = usage evidence) |
| D14 | Minimum target hardware? | Perf Eng |

## Knowledge Gaps Blocking Decisions
- Semantics of Synthesia's musical clock (doc 07 gap 3) — our chosen direction: QPC drives, stream corrects.
- Use of audio as "source of truth" — refuted as evidence, exists only as a hypothesis.
- License/origin of oxisynth — NOT verified in this session (nobody opened the repo).
- Real simultaneous voices of BASSMIDI on target hardware — unmeasured.
- How Synthesia handles device hot-plug — no evidence.

## Pending Investigation Items (next Grill Sessions)
1. Physical MIDI→sound benchmark with the MPK (requires Maintainer participation to press keys).
2. License verification of synthesis candidates (D3).
3. IPC PoC (D12) against doc 05 targets.
4. Targeted Synthesia evaluation: expected×actual comparison (`evaluator`) — authorized decompilation pending a new round.
