> **語言：** [Français](../../../fr/planning/grill-002/05-performance.md) · [Português (BR)](../../../pt-BR/planning/grill-002/05-performance.md) · [English (US)](../../../en-US/planning/grill-002/05-performance.md) · **繁體中文**

# GRILL 002 —— Performance Engineer（批判後精修 + 新前提）

狀態：提案。在**量測**（測試台）之前，沒有任何數字具約束力。前提：非商業作品集；PHP 以程序分隔（可作為基準對象）；Docker 4–6 GB 作為候選場景；實體 AKAI MPK Mk II 可用。

## 1. 決策

| D# | 決策 | 論據 |
|---|---|---|
| D5 | **兩個**測試台上的基準：(a) Windows 裸機 + 實體 MPK → 延遲/underruns/聲部；(b) Docker 4/6 GB → **僅**吞吐/記憶體/負載（PHP-FPM+Rust 並列） | 批判 T6：VM 中退化的計時器（約 0.5–1 ms）與音訊 null 使延遲無效；Synthesia 使用 timeBeginPeriod（C9）→ 對真實計時器敏感 |
| D10 | **分段** e2e 預算（影格渲染是平行執行緒，不構成競爭）：MIDI-in→事件 ≤1 ms + 排程→合成 ≤1 ms + 音訊緩衝 ≤8 ms = **名目 e2e ≤10 ms；p99 ≤16 ms（1 frame）；絕對上限 20 ms** | GRILL 001 承認緩衝+frame 在同一預算上競爭 —— 已修正；≥10 ms 被音樂家感知（音樂延遲共識） |
| D13 | timeBeginPeriod：排除**前**先 A/B 協定（見 §2.3） | 證據 C9：Synthesia **使用**它；不量測就排除 = 對唯一證據下注反方 |
| D14 | 基準邊界：以**負載領域**比較，絕不 GC↔即時 | 見 §4 |

## 2. 基準測試

**2.1 測試台 (a) 裸機 —— 延遲（時間目標的唯一來源）。** 流程：
1. **先校準儀器**：MPK→PC 有自身的 USB 延遲（典型 ~1–3 ms）；以回應錄音/音訊或 loopMIDI 基線量測。任何 e2e 目標都要**減去**控制器延遲（否則應用程式替控制器背鍋）。
2. **MIDI-in→事件**：實體 MPK + 加時間戳的 callback（入口點 QPC）；10 分鐘即興演奏 + 突發產生器（人類 + 經第二「埠」的虛擬 loopback 注入腳本）的 p50/p99。
3. **可聽 e2e**：人類演奏，以硬體音訊分接器量測（輸出→擷取輸入）或雙時間戳方法（事件→合成器 callback→underrun 計數器）；10 分鐘會話；記錄 underruns。
4. **場景 B 聲部**：16 通道 × 16→128 聲部、固定 soundfont；CPU %、RSS、underruns → 以數字裁決 64 vs 128 的分歧。
5. **必須有人類參與**：約 3 次 10 分鐘會話（MPK 持有者）+ 記錄主觀感受（音訊時機的前後評分）。沒有人類，就沒有「可演奏」目標。
6. **timeBeginPeriod A/B（D13）**：同一二進位、2 次 60 秒執行，ON vs OFF；指標 = 排程喚醒抖動（1 ms 的 Sleep/await，直方圖）、MIDI-in callback 抖動、e2e p99。規則：僅在 delta p99 < 自身變異數噪音（相對 <10%）時排除。註記 Win10 2004+：每程序計時器行為已改變 —— 在實際目標 Windows 上量測。

**2.2 測試台 (b) Docker 4/6 GB —— 吞吐/記憶體/負載（永不延遲）。**
相關場景：**目錄/API**（req/s、HTTP p50/p99 —— 請求延遲是負載量測，非即時）、**事件佇列**（持續 ev/s、RSS、損失）、**記憶體**（PHP-FPM vs Rust 程序並列的 RSS/cgroup）。**為何不是音訊/延遲**：容器中無真實音訊裝置（音訊 null = 不量測 e2e）、VM 計時器退化解析度（約 0.5–1 ms）、vCPU 排程引入不可預測暫停 —— 在其中量測 p99 會驗證一個錯誤的數字。音訊 null 僅用於事件吞吐與內部計數器。

## 3. PHP vs Rust（前提授權的公平協定）
- **任務 1（計算）**：解析 1,000 個 MIDI 事件 + 統計聚合（按通道/音符計數）。Rust（criterion）vs PHP 8 腳本；量測總時間與 RSS。公平：同一輸入檔、同一結果。
- **任務 2（目錄 API）**：同一端點（曲目清單），PHP-FPM+opcache vs Rust 二進位；遞增 N req/s（wrk/hey），量測 p50/p99 與 RSS。
- **不比較**：PHP 的 GC 暫停 vs Rust 的即時保證（不同領域）；框架冷啟動 vs 音訊熱路徑；也不用結果把熱路徑搬到 PHP —— 結果僅文件化為何邊界落在程序+佇列（GRILL 001 §3 的 05，維持不變）。

## 4. 修訂目標（單一表格 —— 在測試台 (a) 執行前全部為「願望」）

| 指標 | 目標 | 狀態 | 來源/論據 |
|---|---|---|---|
| MIDI-in→排程事件 | p99 ≤1 ms | 願望 | WinMM+USB 管線典型；取決於 D13 的 A/B |
| e2e MIDI→音訊 | ≤10 ms 名目；**p99 ≤16 ms；上限 20 ms** | 願望 | 分段預算（D10）；8 ms 緩衝 + ~2 ms 管線 |
| Frame 60 fps | ≤16.6 ms，frame p99 ≤14 ms | 願望 | 60 fps 定義；平行執行緒 |
| 時鐘抖動（QPC） | ≤1 ms 漂移/分鐘 | 願望 | 維持 GRILL 001 遺產；以假 Clock 驗證 |
| 同時聲部 | v1 = 64；場景 B 量測 128 | 願望→量測 | soundfont 的權重大於架構；64 是保守下限 |
| MIDI 突發 | ≥1,000 ev/s，有界佇列，0 丟失 | 願望 | 確定性產生器（loopback） |
| Underruns | 10 分鐘會話 0 次 | 願望（二元） | 測試台 (a) 附 MPK |
| 目錄/API 吞吐（Docker） | 量測，無預設目標 | 待量測 | 回報數字，不驗證目標 |

## 5. 測試（摘要）
- **單元**：trait Clock + 假 Clock（確定性時間，無真實 Sleep）；evaluator 以固定 MIDI 案例 —— 含帶狀態的 CC64 踏板（批判 A5：被維持的音符 ≠ 同時）；SPSC 佇列 property 測試（0 丟失、順序）。
- **整合**：虛擬 MIDI loopback（trait MidiBackend 後的測試 backend）；含 underrun 計數器的音訊 null sink。
- **離屏煙霧**：以假 renderer 渲染影格 —— 在 CI 運行。
- **CI**：單元 + 虛擬整合 + 煙霧 + 計算基準（任務 1）選配。**僅 Maintainer 機器**：所有涉及實體 MPK、D13 的 A/B、聲部場景 B、Docker 4/6 GB 基準。CI 中**永不**有實體 MIDI。

## 6. 風險
1. MPK 自身延遲污染 e2e → 先校準儀器（§2.1.1），否則目標看起來會系統性偏差。
2. D13 的 A/B 需要配對會話（同一機器、同一背景負載）—— 草率的執行會產生雙向的噪音與假結論。
3. PHP-FPM + 大型 soundfont 一起可能超過 4–6 GB —— 分別量測兩端（繼承 T6/05）。
4. 64/128 聲部分歧只有在場景 B 執行後才能裁決 —— 在 Maintainer 設定 64 為預設前不要下結論。
5. 名目 e2e ≤10 ms 目標取決於所選緩衝（假設 8 ms）；若音訊在 Maintainer 硬體上需要更大緩衝，D10 重新校準 —— 分段層級存活，數字不保證。

## XXX（給 Maintainer 的問題）
1. 主機上以 WASAPI 還是 ASIO 為目標？（決定 D10「≤8 ms」背後的真實緩衝）
2. 你接受 MPK 校準協定作為量測會話的前提嗎？
3. 確認 Docker 基準僅涵蓋目錄/API/佇列（無音訊），且 PHP-vs-Rust 結果僅文件化邊界，不作為重設計的輸入？
