> **語言：** [Français](../../../fr/planning/grill-002/09-maintainer-approval.md) · [Português (BR)](../../../pt-BR/planning/grill-002/09-maintainer-approval.md) · [English (US)](../../../en-US/planning/grill-002/09-maintainer-approval.md) · **繁體中文**

# GRILL 002 —— 等待 Maintainer 核准

以下皆未核准。以 ✔/✘ 勾選或在 XXX 回答。

## 實作阻礙
| # | 決策 | 桌面建議 | 你的核准 |
|---|---|---|---|
| A1 | D1：**現在**即非商業作品集；BASS 以**策略性**（非法律）否決排除 | 是/否 | XXX |
| A2 | D2：遊戲在 **Rust 原生**視窗（egui/eframe）；Laravel 僅用於 Web 平台 | 是/否 | XXX |
| A3 | D3：FluidSynth 2.4.8 經 DLL（LGPL，動態連結）作為 v1 引擎；oxisynth = 附條件於 T5 的實驗；TinySoundFont 淘汰 | 是/否 | XXX |
| A4 | D4：v1 用 midir（WinMM） | 是/否 | XXX |
| A5 | D5：延遲僅在裸機；Docker 僅吞吐/記憶體 | 是/否 | XXX |
| A6 | D6：v1 僅 Windows；midir-Android 驗證前凍結行動假說 | 是/否 | XXX |

## v1 範圍
| # | 決策 | 建議 | 核准 |
|---|---|---|---|
| A7 | D7：v1 有標籤；樂譜在第 2 階段 | 是/否 | XXX |
| A8 | D8：發光鍵盤在第 2 階段（v1 螢幕高亮） | 是/否 | XXX |
| A9 | D9：1 個內建 SF2（+驗證 SF2 授權）；使用者 soundfont 第 2 階段 | 是/否 | XXX |
| A10 | D11：3 個指標（節奏、旋律、總分） | 是/否 | XXX |
| A11 | D12：pipe 取消；契約 = 2 個 HTTP JSON 端點 | 是/否 | XXX |
| A12 | D13：timeBeginPeriod 預設 ON，排除前先 A/B | 是/否 | XXX |

## 個人/策略資訊（XXX —— 只有你能回答）
| # | 問題 | 為何重要 |
|---|---|---|
| XXX-1 | D14：開發筆電的硬體（CPU/RAM/音訊）？ | D10 假說的校準 |
| XXX-2 | 專案時程內有真實商業化意圖嗎？ | 若有，重新開啟授權評估（BASS 價格、LGPL 與商業用途） |
| XXX-3 | v1 離線進度：append-only 佇列 + 同步（建議）或僅線上（更簡單）？ | 持久化（X5/X6） |
| XXX-4 | Laravel 的設定檔認證（帳號？）或匿名本地設定檔？ | 安全/M5 範圍 |
| XXX-5 | 首選的託管 CI 供應商？ | 管線（07） |
| XXX-6 | 驗證授權後接受使用 FluidR3_GM soundfont，還是指定其他 SF2？ | D9 |
| XXX-7 | 里程碑 M2 的實體測試能依賴你嗎（可用性/參與）？ | 測試台 A |

## 建議的解決順序
A1 → A2 → A3（若偏好 oxisynth 則附 T5 驗證）→ A4–A6 → 範圍 → XXX-1..7。A1–A6 核准後，M0 可在新一輪（EXEC）啟動。
— OpenCode — GLM-5.3 Flash
