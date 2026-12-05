> **Language:** [Français](../../fr/benchmarks/m0-calibration.md) · [Português (BR)](../../pt-BR/benchmarks/m0-calibration.md) · **English (US)**

# M0/R02 Calibration Bench — Physical MIDI Input & Clock

Status: **Ready for bare-metal physical execution (AKAI MPK Mini Mk II measurements pending Maintainer intervention).**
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

- **MPK enumeration (`--list`):** *PENDING PHYSICAL EXECUTION*
- **60 s timer jitter (`--bench-timer`):** *PENDING PHYSICAL EXECUTION*
- **Physical MPK capture ≥ 200 events (`--capture`):** *PENDING PHYSICAL EXECUTION*
