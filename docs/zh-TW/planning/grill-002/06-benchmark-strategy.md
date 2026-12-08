> **語言：** [Français](../../../fr/planning/grill-002/06-benchmark-strategy.md) · [Português (BR)](../../../pt-BR/planning/grill-002/06-benchmark-strategy.md) · [English (US)](../../../en-US/planning/grill-002/06-benchmark-strategy.md) · **繁體中文**

# GRILL 002 —— 基準測試策略（D5、D10、D13）

狀態：計畫；無任何量測數字。D10 的所有值皆為**測試台假說**（M0）。

## 測試台 A —— Windows 裸機（e2e 延遲）
- 前提：**先校準 MPK 自身延遲**（裝置上的事件 → 應用程式內的時間戳），並在評估應用程式前自 e2e 中扣除。
- 場景 1（M0）：`timeBeginPeriod` ON/OFF 的配對量測（60 秒配對，同一負載）：喚醒抖動、MIDI callback 抖動、e2e p99。僅在 delta < 變異數 10% 時排除開關（D13；證據 C9）。
- 場景 2（M2/M4）：真實 MIDI-in（MPK，由 Maintainer 按鍵）→ 聲音：名目 e2e ≤10 ms、p99 ≤16 ms、上限 20 ms（假說）；在 N≥1,000 個事件上量測 p50/p99。
- 場景 3（M3）：密集渲染（音符的合成負載；目標：60 fps 且每影格 p99 ≤14 ms）—— **渲染淘汰準則在 M3 前預先定義**（例如：若 egui 撐不住負載，替換繪製層並保留 `rp-render`）。
- 場景 4「最快的鋼琴家」（M4+）：經虛擬 loopback 的 100→5,000 ev/s 斜坡：0 丟失、有界佇列、穩定延遲。
- 場景 5「虛擬管弦樂團」（M4+）：16 通道 × 16→128 聲部、固定 soundfont：CPU %、RSS、underruns（二元目標：10 分鐘內 0 次）。

## 測試台 B —— Docker 4/6 GB（僅吞吐/記憶體）
- 場景：負載下的 Laravel 目錄/API（req/s、p50/p99、RSS）、事實佇列處理、1,000+ 事件的 Rust 解析/聚合與 PHP 並列（前提授權的比較基準）。
- 指標：cgroup（RSS/限制）、`cpu.stat`（節流）、佇列內部計數器；程序單調時鐘。
- **Docker 中不在範圍**：音樂 e2e 延遲（音訊 null 無法量測；VM 計時器退化約 0.5–1 ms）與聲部/可聽合成。
- RAM 陷阱：PHP-FPM + Rust + 資料共享同一 4/6 GB —— 整體評估前先分別量測兩端。

## PHP × Rust 基準（前提授權）
- 計算領域：10,000 個 MIDI 事件的解析+聚合 → 統計（Rust 二進位 vs PHP 腳本）：總時間、RSS。
- API 領域：目錄端點（Laravel）vs Rust 的等效端點（若存在）：負載下的 req/s 與 p99。
- **禁令**：將 PHP 的 GC 與 Rust 的即時保證當作同一指標比較 —— 結果僅文件化按負載領域的邊界（不是語言排名）。

## 結果發布
- 每次量測都記錄在 `docs/planning/benchmarks/`，附日期、硬體（D14 XXX）、完整版本，並標記「願望」→「量測」。
