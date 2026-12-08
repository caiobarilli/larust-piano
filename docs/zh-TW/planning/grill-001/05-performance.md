> **語言：** [Français](../../../fr/planning/grill-001/05-performance.md) · [Português (BR)](../../../pt-BR/planning/grill-001/05-performance.md) · [English (US)](../../../en-US/planning/grill-001/05-performance.md) · **繁體中文**

# GRILL 001 — Performance Engineer（提案 + 批判後修訂）

狀態：提案。所有數字均為來自公開知識的起始目標，**不是**量測值。

## 1. 建議目標（批判後修訂 —— T4）

| 指標 | 建議目標 | 狀態 |
|---|---|---|
| MIDI-in → 排程事件 | p99 ≤ 1 ms | 願望；需要裸機測試台 |
| MIDI-in → 音訊 e2e | ≤ 10 ms 理想 / ≤ 20 ms p99 | 願望；5–10 ms 緩衝 + 16.6 ms frame 已爭搶預算——須與 Graphics（06）協調 |
| Frame 60 fps | ≤ 16.6 ms；p99 ≤ 14 ms | 願望 |
| 時鐘抖動 | ≤ 1 ms 漂移/分鐘 | 願望 |
| 同時聲部 | **64（Perf）vs 128（Audio）——分歧未決** | 無量測；soundfont 的權重大於架構 |
| MIDI 突發 | ≥ 1,000 ev/s，有界佇列，0 丟失 | 願望 |
| Underruns | 10 分鐘會話中 0 次 | 二元目標 |

*（批判：「沒有測試台的目標只是散文」——採納：在實體基準之前，任何目標皆不具約束力。）*

## 2. 基準測試
- **場景 A「最快的鋼琴家」**：確定性產生器經 MIDI loopback 注入 100→5,000 ev/s 的斜坡；量測丟失（in vs out）、延遲 p50/p99（注入→callback）、佇列增長。
- **場景 B「虛擬管弦樂團」**：16 通道 × 16→128 聲部、固定 soundfont；CPU %、RSS、underruns。
- **Docker 4/6 GB**（修訂 —— T6）：**僅**適用於吞吐與記憶體（音訊 null，VM 中計時器退化約 0.5–1 ms，WSL2 下）。**所有延遲目標都需要 Windows 裸機 + 實體 MIDI**——此前提 5 位專家都沒放進自己的計畫；由批判加入。
- 指標：RSS/cgroup、`cpu.stat`、內部佇列/underrun 計數器；程序單調時鐘（絕非 wall-time）。
- RAM 陷阱：PHP-FPM + 大型 soundfont 一起可能超過 4–6 GB——分別量測兩端。

## 3. PHP vs Rust（誠實的邊界）
- **Rust**：音訊迴圈（無 > 約 1 ms 的不可預測暫停）、MIDI 排程、60 fps 渲染、合成/聲部、音符熱路徑。準則：任何需要**保證**無執行時暫停之 p99 的程式碼。
- **PHP/Laravel**：目錄、Web API、帳號、CRUD、統計（C16）——> 100 ms 的人類延遲可接受。
- **界線**：PHP 無法保證持續的 p99 < 約 10 ms（GC + 請求模型）。**設計禁令：PHP 程序絕不同步呼叫音訊執行緒**——僅透過冪等指令佇列 + 聚合事件回傳。

## 4. 沿用的 Synthesia 概念（非程式碼）
1. 點陣化文字快取（標籤教訓 10.9）；2. 目錄離開影格路徑（10.8）；3. MIDI→音訊的 lock-free SPSC 佇列（C10：SRW/condvars/SList）；4. QPC 單調時鐘作為唯一時間來源 + `timeBeginPeriod` **直到有反證**（C9 證明 Synthesia 使用它；排除它的假說已被批判 T6 降級——先量測）；5. 優雅降級（C13）。

## 5. 陷阱
- 音訊迴圈中的 PHP GC：結構性禁止（以程序+佇列劃界）。
- 渲染永不等待 IO（教訓 10.8）——載入放進 threadpool。
- 音訊熱路徑上不得有按事件/按影格的新配置（預配置聲部/訊息）。

## 給 Maintainer 的問題
1. 主機上的目標音訊 backend（WASAPI/ASIO？）——定義 e2e 目標。
2. Docker 基準是否量測延遲？（批判回答：不）
3. 你接受 PHP↔Rust 邊界 = 分離程序 + 佇列（IPC 成本）嗎？
4. 目標最低硬體規格？
