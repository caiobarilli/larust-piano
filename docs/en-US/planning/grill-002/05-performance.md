> **Language:** [Français](../../../fr/planning/grill-002/05-performance.md) · [Português (BR)](../../../pt-BR/planning/grill-002/05-performance.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-002/05-performance.md)

# GRILL 002 — Performance Engineer (Post-Critique Refinement + New Premises)

Status: proposal. No number is binding before MEASUREMENT (bench). Premises: non-commercial portfolio; PHP separated by process (may be benchmarked); Docker 4–6 GB as candidate scenario; real AKAI MPK Mk II available.

## 1. Decisions

| D# | Decision | Rationale |
|---|---|---|
| D5 | Benchmark on TWO benches: (a) bare-metal Windows + real MPK → latency/underruns/voices; (b) Docker 4/6 GB → ONLY throughput/memory/load (PHP-FPM+Rust side-by-side) | Critique T6: degraded VM timers (~0.5–1 ms) and null audio invalidate latency; Synthesia uses timeBeginPeriod (C9) → sensitive to real timers |
| D10 | Componentized e2e budget (frame rendering is a parallel thread, does not compete): MIDI-in→event ≤1 ms + scheduling→synth ≤1 ms + audio buffer ≤8 ms = **nominal e2e ≤10 ms; p99 ≤16 ms (1 frame); hard ceiling 20 ms** | GRILL 001 had buffer+frame competing for the same budget — fixed; ≥10 ms is perceptible to musicians (musical latency consensus) |
| D13 | timeBeginPeriod: A/B protocol BEFORE discarding (see §2.3) | Evidence C9: Synthesia USES it; discarding without measuring = betting against the only evidence |
| D14 | Benchmark boundary: compare by workload DOMAIN, never GC↔real-time | See §4 |

## 2. Benchmarks

**2.1 Bench (a) bare metal — latency (sole source of timing targets).** Procedure:
1. **Calibrate the instrument first**: MPK→PC has its own USB latency (~1–3 ms typical); measure it with a recorder/audio-response test or loopMIDI baseline. Every e2e target **subtracts** controller latency (otherwise the app gets blamed for it).
2. **MIDI-in→event**: real MPK + timestamped callback (QPC at entrypoint); p50/p99 over 10 min of spontaneous playing + burst generator (human + script injecting via virtual loopback on the second "port").
3. **Audible e2e**: human plays, measured via hardware audio splitter (Output→capture input) OR two-timestamp method (event→synth callback→underrun counter); 10 min sessions; underrun logging.
4. **Scenario B voices**: 16 channels × 16→128 voices, fixed soundfont; CPU %, RSS, underruns → settles the 64 vs 128 DIVERGENCE with numbers.
5. **Mandatory human participation**: 3 sessions of ~10 min (MPK owner) + recorded subjective feel (note before/after the audio beat). No human, no "playable" target.
6. **timeBeginPeriod A/B (D13)**: same binary, 2 runs of 60 s, ON vs OFF; metrics = scheduled wakeup jitter (1 ms Sleep/await, histogram), MIDI-in callback jitter, e2e p99. Rule: discard only if p99 delta < own variance noise (<10% relative). Note Win10 2004+: per-process timer behavior changed — measure on the actual target Windows.

**2.2 Bench (b) Docker 4/6 GB — throughput/memory/load (NEVER latency).**
Scenarios that make sense: **catalog/API** (req/s, HTTP p50/p99 — request latency is load, not real-time), **event queue** (sustained ev/s, RSS, drops), **memory** (PHP-FPM vs Rust process cgroup/RSS side-by-side). **Why NOT audio/latency**: no real audio device in the container (null audio = does not measure e2e), VM timer degrades resolution (~0.5–1 ms), and vCPU scheduling introduces unpredictable pauses — measuring p99 there would validate a false number. Null audio is useful only for event throughput and internal counters.

## 3. PHP vs Rust (fair design, allowed by premises)
- **Task 1 (compute)**: parse 1,000 MIDI events + aggregate statistics (counts per channel/note). Rust (criterion) vs PHP 8 script; measure total time and RSS. Fair: same input file, same output.
- **Task 2 (catalog API)**: same endpoint (song list), PHP-FPM+opcache vs Rust binary; increasing N req/s (wrk/hey), measure p50/p99 and RSS.
- **Do NOT compare**: PHP GC pauses vs Rust real-time guarantees (different domains); framework cold start vs audio hot path; nor use the result to move the hot path to PHP — the result only documents why the boundary is process+queue (GRILL 001 05 §3, retained).

## 4. Revised Targets (single table — all ASPIRATION until bench (a) runs)

| Metric | Target | Status | Source/Rationale |
|---|---|---|---|
| MIDI-in→scheduled event | p99 ≤1 ms | ASPIRATION | typical of WinMM+USB pipeline; depends on D13 A/B |
| e2e MIDI→audio | ≤10 ms nominal; **p99 ≤16 ms; ceiling 20 ms** | ASPIRATION | componentized budget (D10); 8 ms buffer + ~2 ms pipeline |
| 60 fps frame | ≤16.6 ms, frame p99 ≤14 ms | ASPIRATION | definition of 60 fps; parallel thread |
| Clock jitter (QPC) | ≤1 ms drift/min | ASPIRATION | keep GRILL 001 inheritance; validate with fake Clock |
| Simultaneous voices | v1 = 64; measure 128 in Scenario B | ASPIRATION→MEASURED | soundfont weighs more than architecture; 64 is the conservative floor |
| MIDI burst | ≥1,000 ev/s, bounded queue, 0 loss | ASPIRATION | deterministic generator (loopback) |
| Underruns | 0 over a 10 min session | ASPIRATION (binary) | bench (a) with MPK |
| Catalog/API throughput (Docker) | MEASURED, no prior target | MEASUREMENT pending | reports a number, does not validate a target |

## 5. Testing (summary)
- **Unit**: Clock trait + fake Clock (deterministic time, no real Sleep); evaluator with fixed MIDI fixtures — including stateful CC64 pedal (critique A5: sustained notes ≠ simultaneous); SPSC queue property test (0 loss, ordering).
- **Integration**: virtual MIDI loopback (test backend behind MidiBackend trait); null audio sink with underrun counters.
- **Offscreen smoke**: frame render with fake renderer — runs in CI.
- **CI**: unit + virtual integration + smoke + compute benches (Task 1) optional. **Maintainer's machine only**: everything with physical MPK, D13 A/B, Scenario B voices, Docker 4/6 GB benches. Physical MIDI NEVER in CI.

## 6. Risks
1. MPK's own latency contaminating e2e → calibrate instrument first (§2.1.1) or targets will appear systematically worse than reality.
2. D13 A/B requires paired sessions (same machine, same background load) — sloppy execution produces noise and false conclusions in either direction.
3. PHP-FPM + large soundfont together may exceed 4–6 GB — measure each side separately (inherited from T6/05).
4. The 64/128 voices divergence only closes after Scenario B runs — do not close before the Maintainer sets default 64.
5. Nominal e2e ≤10 ms depends on the chosen buffer (8 ms assumed); if audio requires a larger buffer on the Maintainer's hardware, D10 recalibrates — the componentized hierarchy survives, the number does not.

## XXX (questions for the Maintainer)
1. WASAPI or ASIO as host target? (defines the real buffer behind D10's "≤8 ms").
2. Do you accept the MPK calibration protocol as a prerequisite for the measurement session?
3. Do you confirm that the Docker benchmark covers only catalog/API/queue (no audio) and that PHP-vs-Rust results document the boundary rather than driving a redesign?
