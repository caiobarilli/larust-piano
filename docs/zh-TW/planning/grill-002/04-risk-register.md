> **語言：** [Français](../../../fr/planning/grill-002/04-risk-register.md) · [Português (BR)](../../../pt-BR/planning/grill-002/04-risk-register.md) · [English (US)](../../../en-US/planning/grill-002/04-risk-register.md) · **繁體中文**

# GRILL 002 —— 風險登錄

| ID | 風險 | 機率 | 衝擊 | 建議緩解 | 負責 |
|---|---|---|---|---|---|
| R1 | **T5（oxisynth LGPL/衍生）**處理不當，迫使路線圖中途更換引擎 | 中 | 高 | `trait SynthEngine` + M2 **之前**決策；oxisynth 僅作實驗 | Maintainer |
| R2 | FluidSynth-DLL：DLL 散布 + 遺忘 LGPL 義務 | 中 | 中 | release 管線中的合規清單（註明 LGPL、允許替換、散布 DLL） | Architect |
| R3 | 內建 SF2（FluidR3_GM）授權未驗證 | 低 | 高 | 內建**之前**驗證（D9）；替代：其他授權已文件化的 SF2 | Maintainer |
| R4 | egui 撐不住密集場景（未量測的假說） | 中 | 中 | **預先寫定**的渲染淘汰準則（M3 前）；`rp-render` 以資料呈現，可替換繪製 | Graphics |
| R5 | midir-Android 不可行 → 行動未來受阻 | 未知 | 低（v1） | 在任何決策提及行動前，先花一個下午驗證（D6） | Architect |
| R6 | MPK 真實延遲 + WinMM 驅動 > 假說（D10） | 中 | 中 | 先 M0 校準；緩衝可設定；備援 WASAPI 獨佔 | Perf |
| R7 | 需要 timeBeginPeriod 而遺忘 → 可感知抖動 | 中 | 中 | M0 中配對 A/B（D13）；量測前預設 ON | Perf |
| R8 | 離線佇列與 Laravel 分歧 | 低 | 中 | append-only 無合併；以 session_id 去重；僅線上同步 | Architect |
| R9 | 範圍蔓延（樂譜、發光鍵盤、使用者 soundfont、網路） | 高 | 中 | 路線圖明確將其置於第 2 階段（08） | Maintainer |
| R10 | Windows 上的 FluidSynth：版本正確的建置/DLL | 中 | 中 | 使用官方建置；release 釘選 2.4.8；管線檢查 DLL 存在 | Infra |
| R11 | 未驗證價格即重新考慮 BASS | 低 | 低 | 僅在 D1 轉為商業時：先驗證價格（未驗證） | Maintainer |
| R12 | egui 在 minor 版本間的破壞性變更阻礙升級 | 中 | 低 | lockfile 釘選版本；刻意升級，永不自動 | Architect |

## 目前阻礙（實作前）
1. Maintainer 對 D1–D14 建議的核准（09-maintainer-approval.md）。
2. oxisynth 的 T5 驗證（僅在 Maintainer 較偏好 oxisynth 而非 FluidSynth 時）。
3. 內建 SF2 的授權（D9）。
4. D14（最低硬體）—— XXX。
