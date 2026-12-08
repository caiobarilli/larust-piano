> **Language:** [Français](../../fr/benchmarks/m0-calibration.md) · [Português (BR)](../../pt-BR/benchmarks/m0-calibration.md) · **English (US)** · [繁體中文](../../zh-TW/benchmarks/m0-calibration.md)

# M0/R02 Calibration Bench — Physical MIDI Input & Clock

Status: **Bare-metal measurements executed on 2026-12-07 (AKAI MPK Mini Mk II connected to the Windows host; results in section 5).**
Reference decision: [`ADR 0005`](../../../.ai/adr/0005-midi-fisico-e-calibracao-m0-r02.md).

---

## 1. Empirically verified hardware specifications (D14)

Collected directly from the host (read-only, zero estimated values):

| Field | Verified value (`[OBS]`) |
| --- | --- |
| Model | `Dell Inc. Vostro 3520` |
| Processor | `12th Gen Intel(R) Core(TM) i7-1255U` (10 cores / 12 threads) |
| RAM | `16,849,293,312` bytes (`15.69 GiB` usable / `16 GB` physical) |
| Host OS (bare metal) | `Microsoft Windows 11 Pro 10.0.26300 (Build 26300)` |
| Integrated audio | `Cirrus Logic High Definition Audio` · `Intel Smart Sound (USB / Bluetooth)` |
| MIDI controller | `AKAI MPK Mini Mk II` (`USB\VID_09E8&PID_0045&MI_01`, Microsoft USB MIDI class-compliant driver) |

---

## 2. Strict metric distinction (Truth FIRST)

1. **Timer wakeup jitter (`--bench-timer`):** overshoot measured relative to the target sleep duration (e.g., 1,000 µs) using `MonotonicClock`. Measures OS scheduler granularity, **not** MIDI latency.
2. **Inter-event intervals (`--capture`):** time spacing between consecutive received MIDI events. Reflects human/controller timing, **not** physical USB-to-application latency.
3. **Software queue counters (`received_events`, `dropped_events`, `ignored_messages`):** `dropped_events == 0` confirms zero software queue overflow, **not** the absence of OS driver or USB hardware drops.
4. **Physical end-to-end latency (MIDI→sound, D10):** will be measured in **M2/R06** once the audio synthesis engine is integrated.

---

## 3. D13 status (`timeBeginPeriod` on Windows)

The `engine/` workspace enforces `unsafe_code = "forbid"`. No widely maintained, permissively licensed safe Rust crate wraps `timeBeginPeriod`/`timeEndPeriod` without custom `unsafe` FFI. Per Maintainer directive, **the Windows `timeBeginPeriod` ON/OFF toggle is recorded as a documented pending item** (`ADR 0005`). `--bench-timer` first measures native Windows 11 Build 26300 baseline wakeup jitter to empirically evaluate whether an isolated FFI exception is even warranted.

---

## 4. Reproducible bare-metal Windows procedure

1. Download the `rp-midi-probe-windows-x86_64` artifact (`rp-midi-probe.exe`) produced by the PR's `Engine Physical MIDI (windows-latest)` job, or build natively on Windows:
   ```powershell
   cd engine
   cargo build --release --bin rp-midi-probe --features physical-midi --locked
   ```
2. Connect the **AKAI MPK Mini Mk II** via USB to the Windows bare-metal host.
3. Run the three commands and paste the exact outputs into section 5 below:
   ```powershell
   .\rp-midi-probe.exe --list
   .\rp-midi-probe.exe --bench-timer --seconds 60 --sleep-us 1000
   .\rp-midi-probe.exe --capture "MPK Mini Mk II" --count 200
   ```

---

## 5. Bare-metal measured results

Executed on 2026-12-07, native Windows host (WSL used only to launch the Windows process —
no WSL/Docker in the measurement path), binary from CI artifact
`rp-midi-probe-windows-x86_64` (run 47859666742, job `Engine Physical MIDI (windows-latest)`
= SUCCESS, commit `8cff0ee`):
SHA-256 `dd820b914804f96a96798a990b5133e802c95d01875f5e9e3daa7c610d56c29a`.

### 5.1 MPK enumeration (`--list`)

| ID | Port Name |
| --- | --- |
| 0 | MPK Mini Mk II |

### 5.2 60 s timer jitter (`--bench-timer --seconds 60 --sleep-us 1000`)

| Metric | Value |
| --- | --- |
| OS | `windows` (x86_64) |
| Duration (s) | 60 |
| Target sleep (us) | 1000 |
| Samples | 30483 |
| Mean overshoot (us) | 967.91 |
| Stddev (us) | 543.59 |
| Variance (us^2) | 295487.80 |
| Overshoot p50 / p95 / p99 / max (us) | 997 / 2094 / 2487 / 18449 |

Note (D13): Windows `timeBeginPeriod` ON/OFF toggle remains pending a safe abstraction
(workspace enforces `unsafe_code = "forbid"`). Baseline without the toggle: monotonic-clock
overshoot p99 = 2487 µs (2.5 ms), max 18.4 ms — documented as the hypothesis input for M1/M3
scheduling decisions; a FFI exception would need its own empirical re-benchmark.

### 5.3 Physical MPK capture (`--capture 0 --count 200`), Maintainer playing

| Metric | Value |
| --- | --- |
| Port | `0` (MPK Mini Mk II) |
| Captured events | 200 |
| Total span (ms) | 12277.34 |
| Queue received_events | 200 |
| Queue dropped_events | 0 |
| Ignored messages | 0 |
| Inter-event delta min / p50 / p95 / p99 / max (us) | 922 / 32758 / 202011 / 277240 / 414964 |

Per the probe's own note: inter-event deltas measure human/controller event spacing, not
physical USB-to-app latency; `dropped_events == 0` confirms zero software-queue drops, not
the absence of driver/hardware losses.

### 5.4 Monitor window (45 s, `--monitor 0`), Maintainer playing

| Metric | Value |
| --- | --- |
| Events observed | 112 |
| NoteOn / NoteOff | 56 / 56 (balanced) |
| Velocity min / p50 / max | 1 / 72 / 127 |
| Distinct notes | 25 |
| Queue drops / ignored | 0 / 0 |
| CC events in window | 0 (no CC64/wheel movement captured in this window) |

### 5.5 M0/R02 exit criteria (roadmap GRILL 003)

- Measurements recorded in `docs/{fr,pt-BR,en-US}/benchmarks/m0-calibration.md`: **met**.
- Zero software-queue drops under physical play: **met** (0 drops / 0 ignored in both runs).
- NoteOn/NoteOff integrity: **met** (56/56 balanced; `PianoState` sounding counts consistent).
- Timer baseline (D13) measured: **met** (§5.2); the `timeBeginPeriod` toggle stays a
  documented pending item pending a safe abstraction.
- Physical e2e latency: **explicitly out of scope** for M0/R02 (D10 — measured in M2/R06
  once the synthesis engine exists); no e2e claim is made here.

### 5.6 Methodology limitations

1. One 60 s timer run and two physical play sessions (200-event capture + 45 s monitor);
   not an exhaustive statistical campaign across days/temperature profiles.
2. The monitor window included no CC/sustain movement; CC64 handling remains validated by
   unit tests only in this rodada.
3. Timestamps come from the process-side `MonotonicClock` at a 500 µs poll interval
   (`POLL_INTERVAL`); USB/driver-side latency is not observable with this tooling.
