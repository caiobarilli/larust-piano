> **語言：** [Français](../../../fr/planning/grill-002/01-technical-decisions.md) · [Português (BR)](../../../pt-BR/planning/grill-002/01-technical-decisions.md) · [English (US)](../../../en-US/planning/grill-002/01-technical-decisions.md) · **繁體中文**

# GRILL 002 — 技術決策 D1–D14（附理由的建議）

來源：2026/12/04 的官方驗證（crates.io/GitHub/官方網站 —— 03-dependency-matrix.md）、RECON 001–009、GRILL 001/002 的批判。無任何單方面核准：核准在 09-maintainer-approval.md 中進行。

## D1 —— 商業化：非商業作品集（前提）
- 法律後果：BASS/BASSMIDI（un4seen）**非商業用途免費**（官網確認）；但它依賴供應商表單/授權，且為封閉二進位。
- **建議策略性否決**（非法律性）：封閉二進位會鎖死可能的商業未來；重用 Synthesia 的引擎違反「乾淨且獨立的實作」前提。
- 被排除的替代案：因為 BASS 免費而使用它 —— 理由：對封閉二進位的依賴 + 鎖死商業未來（過早的遷移成本）。
- XXX：若 Maintainer 在專案時程內有真實商業化意圖，請在此登錄。

## D2 —— 遊戲 UI：Rust 原生視窗（egui/eframe）
- 論據：「PHP 永不進入熱路徑」僅在遊戲保持在 Web 堆疊之外時成立；WebView 會在關鍵路徑上重新引入 JS+HTTP 橋接（GRILL 001 的 T8）；egui 原生提供文字/DPI/字型快取（D7 便宜）。
- 被排除的替代案：WebView/Web —— 理由：影格延遲 + 需要正式協定（GRILL 001 分析，批判 8）。
- Laravel 保持為分離的 Web 平台（目錄、設定檔、進度）。

## D3 —— 合成引擎：FluidSynth 2.4.8 經 DLL，動態連結
- 已驗證：LGPL-2.1-or-later；穩定系列 2.4.8（2025 年 8 月）、2.5.2（2025 年 12 月）；成熟度**非常高**；動態連結即使在封閉產品中也可使用（義務：註明 LGPL、允許替換函式庫、散布 DLL）。
- **oxisynth**：繼承 LGPL-2.1（FluidSynth 衍生作品的跡象）、0.1.0、單一維護者 —— 成熟度不足且法律風險未解除（T5 未決：無人驗證過程式碼中的衍生）。重新分類：M2 在 `trait SynthEngine` 後的**實驗**，附條件於驗證儲存庫。
- **TinySoundFont**：MIT，但無內建 reverb/chorus 且 DSP 簡化 —— 對鋼琴而言可聽見的品質缺陷。已**淘汰**。
- BASS：見 D1（策略性否決）。
- 被排除的替代案：自研合成 —— 理由：成本高，作品集不需要重新發明 SF2（簡單至上）。

## D4 —— MIDI backend：midir 0.11.2（MIT），v1 用 WinMM
- 已驗證：MIT；自 2015 年起，每年約 64.2 萬次下載；features winrt/WinMIDI2；涵蓋 WinMM/WinRT/CoreMIDI/ALSA/JACK/WebMIDI。
- 論據：1 個 crate 今日涵蓋 Windows、稍後涵蓋其他 OS；Synthesia 維護 3 個 backend（C6）——我們維護 trait 與 1 個 backend。
- 被排除：自製 WinMM 綁定（複製 midir 無增益）；新 MIDI Services（Midi2）——今日**無**可用 crate（已驗證）；WinRT 經 feature 在第 2 階段。

## D5 —— 基準測試台：雙軌
- Windows 裸機 + 實體 MPK：**所有**延遲目標（VM 中計時器退化扭曲 p99；音訊 null 不量測 e2e）。
- Docker 4/6 GB：吞吐/記憶體/負載（目錄、API、佇列）——永不量測音樂延遲。
- 證據：GRILL 001 批判第 3 點 + GRILL 002 的 Performance。

## D6 —— 平台：v1 僅 Windows
- 領域的 trait（MidiBackend、SynthEngine、Clock、場景）保證重用；**midir-Android 未驗證**——在提及行動裝置的任何決策前，需要一個下午的驗證。
- 被排除：v1 跨平台 —— 無觀眾的成本（作品集），行動裝置是「未來可能」（在 X4 驗證前是幽靈前提）。

## D7 —— v1 有標籤；樂譜在第 2 階段
- egui 免費提供標籤（字型快取 —— Synthesia 教訓 10.9）；樂譜需要 MusicXML 解析器（一整部史詩；Synthesia 10.8 自己承認未利用額外資訊）。

## D8 —— 發光鍵盤：第 2 階段
- v1：螢幕上的按鍵高亮；到硬體的 midiOut 從 M5+ 開始（沒有它也能測試 MPK）。

## D9 —— Soundfont：1 個內建 SF2 + 組態覆蓋
- FluidR3_GM 被引用為候選 —— **SF2 授權未驗證**：內建前必須驗證。
- 使用者 soundfont：第 2 階段（管理 UI = 額外範圍）。

## D10 —— 延遲：分段 e2e 預算（測試台假說）
- MIDI-in→事件 ≤1 ms｜排程→合成 ≤1 ms｜緩衝 ≤8 ms ⇒ 名目 ≤10 ms，p99 ≤16 ms（1 frame），上限 20 ms。
- 影格渲染在平行執行緒上（不與 e2e 競爭）。
- **這些是 M0 待校準的假說**——先校準 MPK 自身的延遲（否則控制器代替應用程式付帳）。採納 DA 2 建議：從「目標」更名為「測試台假說」。

## D11 —— v1 指標：節奏、旋律、曲目總數
- C16 的 schema（Synthesia：statRhythm/statMelody/statTotalSongs/statFirstSong/statNotesHeld/statTotalNotes/statRecall）為模型提供資訊；v1 記錄 3 個指標並將 schema 準備好。

## D12 —— pipe PoC：取消
- D2=原生消除了熱路徑中的第二個程序。Laravel↔Rust 契約 = 2 個版本化 HTTP JSON 端點：GET 目錄/設定檔；POST 會話事實（冪等，以 session_id 去重，練習結束時）。無目錄的離線 = 含內建 SF2 的練習模式（已文件化的決策）。

## D13 —— timeBeginPeriod：排除前先做配對 A/B
- 證據 C9：Synthesia 使用它。協定：60 秒 ON vs OFF，同一機器/負載；指標：喚醒抖動、MIDI callback 抖動、e2e p99；僅在 delta < 變異數 10% 時排除。

## D14 —— 最低硬體：XXX
- Maintainer 的個人資訊（當前筆記型電腦）。僅影響校準，不影響架構。
