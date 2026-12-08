> **Language:** [Français](../../../fr/planning/grill-001/06-critical-review.md) · [Português (BR)](../../../pt-BR/planning/grill-001/06-critical-review.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-001/06-critical-review.md)

# GRILL 001 — Devil's Advocate (consolidated critique)

Sources: proposals from the 5 specialists (01–05) + coordinator tensions T1–T8.

## Severe Attacks (checked against evidence)

1. **T2 RESOLVED BY EVIDENCE — against Perf Eng.** Synthesia's clock is QPC (C15, shared with `win10-midi.dll`); the UI↔BASS-position link is gap 3 of doc 07 (NOT observed). "Audio is the source of truth for time" = unsupported hypothesis. What survives: **monotonic QPC clock drives; stream position corrects** (Graphics' formulation).
2. **Mutually inconsistent latency targets.** 5–10 ms buffer (Audio) + 16.6 ms frame (Graphics) already consume the ≤10 ms e2e budget; 64 voices (Perf) vs 128 (Audio) — two numbers, zero measurements. Targets without a testbench = prose. → Downgraded to aspirations (05); bare-metal benchmark becomes a prerequisite.
3. **Docker as a latency testbench self-destructs (T6).** Perf Eng itself admits degraded timers and null audio in VMs — then proposes validating p99 ≤1 ms there. Docker is valid only for throughput/memory. Latency = bare-metal Windows.
4. **T5 = unverified legal risk.** oxisynth is a translation/reimplementation of FluidSynth (LGPL); if it is a derivative work, it inherits license obligations. Nobody opened the repository. Double standard: "probable veto on BASS" got due diligence; the preferred candidate did not. → decision blocked until verified.
5. **"Chords = simultaneous NoteOns" is a naive model.** Synthesia uses STATEFUL `MidiState`/`Track`/`Event`/`Channel` (C6): a note sustained by pedal CC64 is not "simultaneous". Melody practice and the evaluator need stateful note semantics. → Minimal `MidiEvent` kept, but with a note/pedal state machine above it (not temporal coalescing).
6. **`timeBeginPeriod`: Audio's hypothesis contradicts the evidence.** C9 shows Synthesia USES `timeBeginPeriod`. Dropping it before measuring = betting against the only available evidence. → keep until measured.
7. **4 rendering candidates without an elimination criterion** = procrastination. → the Maintainer eliminates using doc 03 criteria (3).
8. **"Rust facade with few commands" + web UI = reinventing RPC.** If Laravel/web controls the session (T7/T8), pipes with manual marshalling cost gRPC's complexity without its benefits. → boundary blocked until native window vs web is decided.

## What Survived (attacked and still standing)
- `MidiBackend` trait + stable IDs + test loopback (mirrors C6 — 3 backends behind `MidiComm*`).
- Graceful degradation + synth version gate (C13).
- PHP out of the audio path; hot path with zero per-event allocation (by principle).
- Injectable clock + MIDI loopback + offscreen renderer (only concrete testability proposed).
- Layered pipeline + temporal culling (structure, not implementation).
- Architect's v1 cuts (anti-complexity).

## Contradictions Between Specialists (log)
- 64 vs 128 voices (Perf vs Audio) — open.
- WinRT-preferred (MIDI) vs 1-backend-v1 (Architect) — critique arbitrated the WINMM floor as consistent with "fallback"; final decision = Maintainer (T1).
- `tick_µs` vs stream position (T3) — both hypotheses (doc 07 gap 3); requires a single decision-maker.
- "Audio source of truth" (Perf) × "audio corrects" (Graphics) — resolved by evidence (1).

## Decisions the Critique Pushes to the Maintainer
1. Verify oxisynth's license and completeness BEFORE any commitment to SF2 in Rust — or accept FluidSynth FFI (LGPL) upfront.
2. T1: one backend in v1 — WINMM (universal) or WinRT — and drop the cross-platform assumption.
3. T8/T7: native window vs web — blocks the Laravel↔Rust boundary; if web, "few commands" becomes a documented protocol.
4. Bare-metal Windows + physical MIDI testbench = prerequisite for any latency target.
5. `timeBeginPeriod`: measure before discarding.
