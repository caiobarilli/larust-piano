> **語言：** [Français](../../../fr/planning/grill-002/08-development-roadmap.md) · [Português (BR)](../../../pt-BR/planning/grill-002/08-development-roadmap.md) · [English (US)](../../../en-US/planning/grill-002/08-development-roadmap.md) · **繁體中文**

# GRILL 002 —— v1 增量路線圖

每個里程碑都在可運行、可測試的狀態下結束。Maintainer 核准（09）前不做任何實作。

## M0 —— 測試台與基礎
- trait `Clock`（QPC 單調）+ CI 中假時鐘測試。
- 來自實體 MPK 的 MIDI-in（midir/WinMM）→ 控制台事件日誌。
- **MPK 延遲校準 + `timeBeginPeriod` A/B（D13）** —— 第一個實體測試台。
- 出口條件：MPK 事件以 QPC 時間戳顯示；D10 假說以**量測**數字重新校準。

## M1 —— 螢幕鍵盤
- egui 視窗；繪製的鍵盤；MPK 的 NoteOn/Off 使按鍵亮起（無音訊）。
- 場景以資料呈現（`rp-render`），已與繪製層分離。
- 條件：在 MPK 上演奏使正確按鍵在 <1 影格內亮起。

## M2 —— 聲音（合成引擎）
- `trait SynthEngine` + FluidSynth-DLL（動態連結）+ 內建 SF2（授權已驗證 —— R3）+ headless/null。
- 在 MPK 上彈奏音符經 cpal 緩衝發聲；若 DLL/SF2 無法載入則 fail-fast 並附明確訊息（概念 C13）。
- 條件：量測（非願望）的 e2e p99 並記錄在 `docs/planning/benchmarks/`。
- *選配實驗*：trait 後的 oxisynth —— **僅**在 T5 驗證後。

## M3 —— 落下音符
- 簡單序列器（MIDI 檔案 → 由 `Clock` 排程的事件）+ FallingNotes 場景（時間剔除）+ 音樂時鐘；量測密集渲染。
- **渲染淘汰準則（M3 前寫定）**：若所選繪製層在目標負載下撐不住 60 fps，**僅**替換繪製層（`rp-render` 保持為資料）。
- 出口條件：曲目以與音訊同步的落下音符播放（校正，非下指令 —— T2）。

## M4 —— 旋律模式 + evaluator
- 可暫停時鐘（等待音符）；evaluator（預期×實際，含踏板狀態）→ 事實（節奏、旋律、總分）。
- 「最快的鋼琴家」與「虛擬管弦樂團」基準（測試台 A）。
- 條件：一次練習會話在參考 fixtures 上產生精確事實。

## M5 —— Laravel 平台
- 目錄 + 設定檔；事實 POST（冪等）；Web 進度畫面；append-only 離線佇列。
- 透過 Terraform 部署（獨立 infra 管線）。
- 條件：離線練習 → 事實同步；進度在 Web 上可見。

## 第 2 階段（明確不在 v1）
樂譜/MusicXML、實體發光鍵盤、含 UI 的使用者 soundfont、WinRT/WinMIDI2 backend、應用程式網路/store、細部統計（C16 完整版）、行動裝置（midir-Android 驗證後）。
