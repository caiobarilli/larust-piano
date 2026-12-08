> **Language:** [Français](../../../fr/planning/grill-002/06-benchmark-strategy.md) · [Português (BR)](../../../pt-BR/planning/grill-002/06-benchmark-strategy.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-002/06-benchmark-strategy.md)

# GRILL 002 — Benchmark Strategy (D5, D10, D13)

Status: plan; no measured numbers yet. All D10 values are BENCH HYPOTHESES (M0).

## Bench A — bare-metal Windows (e2e latency)
- Prerequisite: **calibrate the MPK's own latency** (device event → app timestamp) and subtract it from e2e before evaluating the app.
- Scenario 1 (M0): paired runs with `timeBeginPeriod` ON/OFF (60 s paired, same load): wakeup jitter, MIDI callback jitter, e2e p99. Discard the toggle only if delta <10% of variance (D13; evidence C9).
- Scenario 2 (M2/M4): real MIDI-in (MPK, key pressed by Maintainer) → sound: nominal e2e ≤10 ms, p99 ≤16 ms, ceiling 20 ms (hypotheses); measure p50/p99 over N≥1,000 events.
- Scenario 3 (M3): dense render (synthetic note load; target: 60 fps with frame p99 ≤14 ms) — **renderer elimination criteria defined before M3** (e.g., if egui cannot sustain it, swap the painting layer while keeping `rp-render`).
- Scenario 4 "fastest pianist" (M4+): 100→5,000 ev/s ramp via virtual loopback: 0 loss, bounded queue, stable latency.
- Scenario 5 "virtual orchestra" (M4+): 16 channels × 16→128 voices, fixed soundfont: CPU %, RSS, underruns (binary target: 0 over 10 min).

## Bench B — Docker 4/6 GB (throughput/memory only)
- Scenarios: Laravel catalog/API under load (req/s, p50/p99, RSS), facts queue processing, parsing/aggregating 1,000+ events in Rust side-by-side with PHP (comparative benchmark allowed by premise).
- Metrics: cgroup (RSS/limits), `cpu.stat` (throttling), internal queue counters; process monotonic clock.
- **Out of scope in Docker**: musical e2e latency (null audio does not measure it; VM timers degraded ~0.5–1 ms) and audible voices/synthesis.
- RAM trap: PHP-FPM + Rust + data inside the same 4/6 GB — measure each side in isolation before combining them.

## PHP × Rust Benchmark (allowed by premise)
- Compute domain: parse+aggregate 10,000 MIDI events → statistics (Rust binary vs PHP script): total time, RSS.
- API domain: catalog endpoint (Laravel) vs equivalent Rust endpoint (if it exists): req/s and p99 under load.
- **Prohibition**: comparing PHP GC with Rust real-time guarantees as if they were the same metric — results document only the boundary by workload domain (not a language ranking).

## Publishing Results
- Every measurement goes into `docs/planning/benchmarks/` with date, hardware (D14 XXX), exact versions of everything, and labeled ASPIRATION→MEASURED.
