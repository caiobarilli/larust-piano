> **語言：** [Français](../../fr/benchmarks/m0-calibration.md) · [Português (BR)](../../pt-BR/benchmarks/m0-calibration.md) · [English (US)](../../en-US/benchmarks/m0-calibration.md) · **繁體中文**

# M0/R02 校準基準 — 實體 MIDI 輸入與時脈

狀態：**已於 2026/12/07 在裸機執行量測（AKAI MPK Mini Mk II 已連接至 Windows 主機；結果見第 5 節）。**
參考決策：[`ADR 0005`](../../../.ai/adr/0005-midi-fisico-e-calibracao-m0-r02.md)。

---

## 1. 經實證驗證的硬體規格（D14）

直接在主機上蒐集（唯讀，無任何估算值）：

| 欄位 | 驗證值（`[OBS]`） |
| --- | --- |
| 機型 | `Dell Inc. Vostro 3520` |
| 處理器 | `12th Gen Intel(R) Core(TM) i7-1255U`（10 核心 / 12 執行緒） |
| 記憶體 | `16 849 293 312` 位元組（可用 `15.69 GiB` / 實體 `16 GB`） |
| 主機系統（裸機） | `Microsoft Windows 11 Pro 10.0.26300 (Build 26300)` |
| 內建音訊 | `Cirrus Logic High Definition Audio` · `Intel Smart Sound (USB / Bluetooth)` |
| MIDI 控制器 | `AKAI MPK Mini Mk II`（`USB\VID_09E8&PID_0045&MI_01`，Microsoft USB MIDI class-compliant 驅動程式） |

---

## 2. 指標的嚴格區分（真相至上）

1. **計時器喚醒抖動（`--bench-timer`）：** 在 `MonotonicClock` 上量測相對目標睡眠時間（例如 1,000 µs）的超出量（*overshoot*）。量測的是作業系統排程器的粒度，**而非** MIDI 延遲。
2. **事件間間隔（`--capture`）：** 連續兩個收到的 MIDI 事件之間的時間間隔。反映的是人類/控制器的演奏節奏，**而非** USB→應用程式的實體延遲。
3. **軟體佇列計數器（`received_events`、`dropped_events`、`ignored_messages`）：** `dropped_events == 0` 確認有界記憶體佇列未溢位，**但不能證明** OS 驅動程式或 USB 硬體層級無丟失。
4. **端到端實體延遲（MIDI→聲音，D10）：** 將在 **M2/R06** 音訊合成引擎接入後量測。

---

## 3. D13 狀態（Windows 的 `timeBeginPeriod`）

`engine/` 工作區強制 `unsafe_code = "forbid"`。生態系中不存在安全、有維護且授權寬鬆、能在無專屬 `unsafe` FFI 下封裝 `timeBeginPeriod`/`timeEndPeriod` 的公開 crate。依 Maintainer 指引，**`timeBeginPeriod` 的 ON/OFF 開關已登錄為有依據的待辦事項**（`ADR 0005`）。`--bench-timer` 工具首先量測 Windows 11 Build 26300 的原生基準抖動，以實證評估是否永遠需要單獨的 FFI 例外。

---

## 4. Windows 裸機上的可重現程序

1. 下載 PR 的 job `Engine Physical MIDI (windows-latest)` 所產出的 `rp-midi-probe-windows-x86_64`（`rp-midi-probe.exe`）成品，或在 Windows 上原生編譯：
   ```powershell
   cd engine
   cargo build --release --bin rp-midi-probe --features physical-midi --locked
   ```
2. 將 **AKAI MPK Mini Mk II** 以 USB 連接至 Windows 裸機主機。
3. 執行三個指令，並將確切輸出貼到下方第 5 節：
   ```powershell
   .\rp-midi-probe.exe --list
   .\rp-midi-probe.exe --bench-timer --seconds 60 --sleep-us 1000
   .\rp-midi-probe.exe --capture "MPK Mini Mk II" --count 200
   ```

---

## 5. 裸機量測結果

2026/12/07 執行，Windows 原生主機（WSL 僅用於啟動 Windows 程序——量測路徑中沒有 WSL/Docker），二進位來自 CI 成品
`rp-midi-probe-windows-x86_64`（run 47859666742，job `Engine Physical MIDI (windows-latest)`
= SUCCESS，commit `8cff0ee`）：
SHA-256 `dd820b914804f96a96798a990b5133e802c95d01875f5e9e3daa7c610d56c29a`。

### 5.1 MPK 列舉（`--list`）

| ID | Port Name |
| --- | --- |
| 0 | MPK Mini Mk II |

### 5.2 時脈抖動 60 秒（`--bench-timer --seconds 60 --sleep-us 1000`）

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

注意（D13）：Windows 的 `timeBeginPeriod` ON/OFF 開關仍為有依據的待辦事項
（工作區強制 `unsafe_code = "forbid"`）。未開啟開關的基準：單調時鐘超出量
p99 = 2487 µs（2.5 ms）、最大 18.4 ms——作為 M1/M3 排程決策的已記錄輸入；
任何 FFI 例外都需要自己的重新基準測試。

### 5.3 MPK 實體擷取（`--capture 0 --count 200`），Maintainer 演奏

| Metric | Value |
| --- | --- |
| Port | `0`（MPK Mini Mk II） |
| Captured events | 200 |
| Total span (ms) | 12277.34 |
| Queue received_events | 200 |
| Queue dropped_events | 0 |
| Ignored messages | 0 |
| Inter-event delta min / p50 / p95 / p99 / max (us) | 922 / 32758 / 202011 / 277240 / 414964 |

依照 probe 自身的說明：事件間差值量測的是人類/控制器的間隔，
**不是** USB→應用程式的實體延遲；`dropped_events == 0` 確認軟體佇列零丟失，
但不能證明驅動程式或硬體端沒有損失。

### 5.4 監控視窗（45 秒，`--monitor 0`），Maintainer 演奏

| Metric | Value |
| --- | --- |
| Events observed | 112 |
| NoteOn / NoteOff | 56 / 56（平衡） |
| Velocity min / p50 / max | 1 / 72 / 127 |
| Distinct notes | 25 |
| Queue drops / ignored | 0 / 0 |
| CC events in window | 0（此視窗未捕捉到任何 CC64/滾輪事件） |

### 5.5 M0/R02 出口條件（roadmap GRILL 003）

- 量測已記錄於 `docs/{fr,pt-BR,en-US,zh-TW}/benchmarks/m0-calibration.md`：**達成**。
- 實體演奏下軟體佇列零丟失：**達成**（兩次會話皆 0 drops / 0 ignored）。
- NoteOn/NoteOff 完整性：**達成**（56/56 平衡；`PianoState` 計數一致）。
- 計時器基準（D13）已量測：**達成**（§5.2）；`timeBeginPeriod` 開關仍為
  有依據的待辦事項，等待安全抽象。
- 端到端實體延遲：**明確不在 M0/R02 範圍內**（D10——於 M2/R06 隨合成引擎量測）；
  此處不提出任何 e2e 宣稱。

### 5.6 方法論限制

1. 一次 60 秒計時器執行與兩次實體會話（200 事件擷取 + 45 秒監控）；
   並非橫跨多天/溫度輪廓的完整統計活動。
2. 監控視窗未包含 CC/sustain 動作；CC64 的處理在本輪僅由單元測試驗證。
3. 時間戳來自程序的 `MonotonicClock`，輪詢間隔 500 µs（`POLL_INTERVAL`）；
   此工具無法觀察 USB/驅動程式端的延遲。
