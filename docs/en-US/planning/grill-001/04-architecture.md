> **Language:** [Français](../../../fr/planning/grill-001/04-architecture.md) · [Português (BR)](../../../pt-BR/planning/grill-001/04-architecture.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-001/04-architecture.md)

# GRILL 001 — Software Architect (proposals + post-critique revision)

Status: proposal (not a decision). Core Laravel+Rust stack given by the Maintainer (not questioned). Evidence: docs 07, 00, 01, 02, 08.

## 1. Laravel ↔ Rust Modularization

| Responsibility | Side | Basis |
|---|---|---|
| Song catalog (MIDI/MusicXML import, metadata, search) | Laravel | CRUD, storage; lesson 10.8 (100x song list) |
| Profiles, progress, statistics (`stat*` from C16) | Laravel | persistence + web screens |
| Practice sessions | Laravel | history |
| Real-time: clock, MIDI, synthesis, note-by-note evaluation, rendering | Rust | latency/determinism (C9/C15; event-driven synthesis doc 02) |

**Boundaries (criteria, not final choice)**: FFI ruled out because it couples crash domains (synthesis can crash the web server); named pipes/binary for event streams; gRPC is overkill in v1. Tiebreaker: latency+backpressure → pipe; CRUD → Laravel HTTP. *(Critique T8: if the game UI is web-based, "Rust facade with few commands" becomes a real protocol — document it or adopt formal RPC; blocks the main boundary.)*

**"Rust Facade"**: few commands (`init`, `load_song`, `start`, `stop`, `event_in`, `state_out`) — mirrors Synthesia's narrow contracts (`GetProcAddress` per symbol, C13).

## 2. Event Lifecycle → Modules (recreated contracts, not code)
1. `midi-input` (Rust): discovery + callbacks → single `MidiEvent`; `MidiBackend` trait.
2. `sequencer` (Rust): tracks/markers → schedules by tick; **injectable Clock trait** (clock derivation is an open gap in Synthesia — doc 07 gap 3; ours becomes: monotonic QPC drives, stream position corrects — critique T2 decision, backed by C15).
3. `synth-out` (Rust): events → synthesis engine (BASSMIDI vs Rust SF2 lib = open decision, license).
4. `evaluator` (Rust): expected×actual → aggregated facts per end-of-phrase (not per note).
5. `progress` (Laravel): consumes facts, persists, displays.

## 3. Testability
- Injectable clock (Clock trait); loopback/scripted MIDI (Synthesia does not expose this — we should); offscreen renderer (abstracted surface from day 1); headless synth with graceful degradation (C13); evaluator with fixed MIDI cases → expected facts.

## 4. Portability (prepare now)
Traits over: device discovery (`DeviceEnumerator` — SetupDi/CM_* is C7), MIDI backends, audio output, Clock, render surface. GDI+/WGL stay in the backend, never in the domain.

## 5. v1 Complexity Cuts (anti-Synthesia)
1 MIDI backend + loopback (not 3); synth fail-fast (C13 fine-grained gating is phase 2); 1 embedded SF2 (no `FontInitUser`); no Bluetooth (`is_bluetooth` cut); no network/store (H2/H3 cut); 3–4 profile metrics (rhythm, melody, total) — C16 informs schema, not UI.

## Risks
- PHP↔Rust musical model duplication can drift → single versioned contract, generated from Rust.
- Wrong boundary chosen early = rewrite → pipe PoC with measured latency before committing.
- Undecided synthesis engine license (BASS paid; oxisynth LGPL-derived NOT verified — critique T5).

## Questions for the Maintainer
1. Game UI: native window (Rust) or web? — BLOCKS the main boundary.
2. Synthesis engine: BASS (license) or SF2 lib (verify oxisynth license first)?
3. Pipe PoC with measured latency before deciding IPC?
4. v1: how many mandatory profile metrics?
