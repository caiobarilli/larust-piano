> **語言：** [Français](../../../fr/planning/grill-002/05-testing-strategy.md) · [Português (BR)](../../../pt-BR/planning/grill-002/05-testing-strategy.md) · [English (US)](../../../en-US/planning/grill-002/05-testing-strategy.md) · **繁體中文**

# GRILL 002 —— 測試策略

原則（繼承 GRILL 001 的批判）：可測試性源於設計——可注入 Clock、MIDI loopback、headless 合成器、以資料呈現的場景。

## 層級
1. **單元（CI）**：`rp-core` —— 音符/踏板狀態機（CC64 維持、note-off vs 踏板）、evaluator 以固定 MIDI 案例 → 預期事實（assert）；假 `Clock` trait（受控時間）；場景的時間剔除（純資料）。
2. **整合（CI）**：腳本化 MIDI loopback → 事件→狀態→evaluator 管線，無音訊；headless/null 合成器（應用程式在無音訊下運行 —— Synthesia 概念 C13）；與 Laravel 的 HTTP 契約以版本化 JSON 範例測試。
3. **視覺煙霧測試（CI 選配）**：`rp-render` 產出場景 → 場景**描述**的確定性快照（不是像素 —— egui 無法快照；故有此分離）。
4. **實體測試台（僅 Maintainer 機器）**：實體 MPK（midi-in→事件→聲音）、`timeBeginPeriod` A/B（D13）、延遲校準（M0）、密集渲染基準（M3）。

## 規則
- 任何 CI 測試都不依賴實體裝置、真實音訊或外部網路。
- 參考 MIDI 案例以版本納入儲存庫（fixtures，非從 Synthesia 錄製）。
- evaluator 是學習引擎的錨：其案例定義建議的評分準則（音符正確性、時機、sustain）—— M4 前由 Maintainer 審查。
