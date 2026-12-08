> **Language:** [Français](../../../fr/planning/grill-001/05-performance.md) · [Português (BR)](../../../pt-BR/planning/grill-001/05-performance.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-001/05-performance.md)

# GRILL 001 — Performance Engineer (proposals + post-critique revision)

Status: proposal. ALL numbers are initial targets from public knowledge, NOT measurements.

## 1. Proposed Targets (revised after critique — T4)

| Metric | Proposed Target | Status |
|---|---|---|
| MIDI-in → scheduled event | p99 ≤ 1 ms | aspiration; requires bare-metal testbench |
| MIDI-in → audio e2e | ≤10 ms ideal / ≤20 ms p99 | aspiration; 5–10 ms buffer + 16.6 ms frame already compete for the budget — reconcile with Graphics (06) |
| 60 fps frame | ≤16.6 ms; p99 ≤14 ms | aspiration |
| Clock jitter | ≤1 ms drift/min | aspiration |
| Simultaneous voices | **64 (Perf) vs 128 (Audio) — open DIVERGENCE** | no measurement; soundfont weighs more than architecture |
| MIDI burst | ≥1,000 ev/s, bounded queue, 0 loss | aspiration |
| Underruns | 0 in a 10-min session | binary target |

*(Critique: "targets without a testbench are prose" — adopted: no target is binding before physical benchmarking.)*

## 2. Benchmarks
- **Scenario A "fastest pianist"**: deterministic generator injects a 100→5,000 ev/s ramp via MIDI loopback; measures loss (in vs out), p50/p99 latency (injection→callback), queue growth.
- **Scenario B "virtual orchestra"**: 16 channels × 16→128 voices, fixed soundfont; CPU %, RSS, underruns.
- **Docker 4/6 GB** (REVISED — T6): valid ONLY for throughput/memory (null audio, degraded VM timers ~0.5–1 ms on WSL2). **Every latency target requires bare-metal Windows with physical MIDI** — a prerequisite none of the 5 specialists had in their plan; added by the critique.
- Metrics: RSS/cgroup, `cpu.stat`, internal queue/underrun counters; process monotonic clock (never wall-time).
- RAM trap: PHP-FPM + large soundfont together can exceed 4–6 GB — measure both sides separately.

## 3. PHP vs Rust (honest boundary)
- **Rust**: audio loop (no unpredictable pause >~1 ms), MIDI scheduling, 60 fps rendering, synthesis/voices, note hot path. Criterion: code that must GUARANTEE p99 with no runtime pause.
- **PHP/Laravel**: catalog, web API, accounts, CRUD, statistics (C16) — human latency >100 ms acceptable.
- **Limit**: PHP cannot guarantee sustained p99 <~10 ms (GC + request model). **Design prohibition: the PHP process never calls the audio thread synchronously** — only an idempotent command queue + aggregated events back.

## 4. Synthesia Concepts to Adopt (not code)
1. Rasterized text cache (10.9 labels lesson); 2. catalog outside the frame path (10.8); 3. lock-free SPSC queue for MIDI→audio events (C10: SRW/condvars/SList); 4. monotonic QPC as the single time source + `timeBeginPeriod` **until proven otherwise** (C9 evidences its use in Synthesia; the hypothesis to drop it was downgraded by critique T6 — measure first); 5. graceful degradation (C13).

## 5. Pitfalls
- PHP GC in the audio loop: structural prohibition (process+queue boundary).
- Rendering never waits on I/O (lesson 10.8) — loads on a threadpool.
- No new allocation per event/frame in the audio hot path (pre-allocated voices/messages).

## Questions for the Maintainer
1. Target audio backend on the host (WASAPI/ASIO?) — defines the e2e target.
2. Does the Docker benchmark measure latency? (critique says: no)
3. Do you accept the PHP↔Rust boundary = separate process + queue (IPC cost)?
4. Minimum target hardware?
