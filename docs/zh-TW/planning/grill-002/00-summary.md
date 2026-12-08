> **語言：** [Français](../../../fr/planning/grill-002/00-summary.md) · [Português (BR)](../../../pt-BR/planning/grill-002/00-summary.md) · [English (US)](../../../en-US/planning/grill-002/00-summary.md) · **繁體中文**

# GRILL 002 — 彙整摘要

日期：2026-12-04｜協調者：OpenCode — GLM-5.3 Flash｜子代理：100% `opencode-go/glm-5.3-flash`（已驗證保證；無 fallback）。

## 參與者
Dependency Matrix Engineer（crates.io/GitHub/官方網站驗證）、Software Architect + Graphics Engineer（合併）、Performance Engineer（第 1 輪）與 Devil's Advocate（第 2 輪，最終批判）。基礎：`docs/research/synthesia/`（RECON 001–009）+ `docs/planning/grill-001/`（提案**未**視為已核准）。

## Maintainer 前提（具約束力）
Laravel+Rust 為專案核心；**PHP 不進入應用程式**（Laravel = 以程序分隔的 Web 平台；PHP 僅存在於比較基準中）；Synthesia = 技術參考；乾淨且獨立的實作；專業作品集（目前非商業）；Terraform + 獨立管線（app × infra）；行動裝置為未來可能；實體 AKAI MPK Mini Mk II；簡單至上。

## 彙整建議 D1–D14（**皆未核准** —— 見 09-maintainer-approval.md）

| D# | 決策 | 單一建議 | 狀態 |
|---|---|---|---|
| D1 | 商業化？ | 非商業作品集（前提）。BASS 在非商業用途法律上免費（官網確認），但建議**策略性否決**（封閉二進位、鎖死未來商業化、複製 Synthesia 的引擎） | 建議；策略 = XXX Maintainer |
| D2 | 遊戲 UI | **Rust 原生視窗**（egui/eframe）；Laravel 遠離熱迴圈；Web 用於目錄/設定檔/進度 | 建議 |
| D3 | 合成引擎 | **FluidSynth 2.4.8 經 DLL + 動態連結**（LGPL-2.1 已確認、成熟、高品質）。oxisynth = M2 的實驗，置於 trait 後，**僅**在儲存庫驗證 T5（衍生作品）之後。TinySoundFont 已**淘汰**（無 reverb/chorus = 可聽見的缺陷）。BASS = 策略性否決（見 D1） | 建議（核心分歧由 DA 2 解決） |
| D4 | MIDI backend | **midir 0.11.2（MIT），v1 用 WinMM backend**；WinRT 稍後經 feature；新 MIDI Services（Midi2）今日無 crate —— 不使用 | 建議 |
| D5 | 測試台 | 延遲：Windows 裸機 + 實體 MPK（需人工參與）。Docker 4/6 GB：僅吞吐/記憶體 | 建議 |
| D6 | 平台 | v1 僅 Windows；可攜性僅透過 trait（MidiBackend、SynthEngine、Clock、場景）；在提及行動裝置的任何決策前，先驗證 midir-Android | 建議 |
| D7 | 標籤/樂譜 | v1 有音符標籤（egui 原生支援文字）；樂譜 = 第 2 階段 | 建議 |
| D8 | 發光鍵盤 | 第 2 階段（midiOut 到硬體）；v1 = 螢幕上的按鍵高亮 | 建議 |
| D9 | Soundfont | 1 個內建 SF2 + 組態覆蓋。**內建前先驗證所選 SF2 的授權**（FluidR3_GM：授權待確認——本輪未驗證） | 建議，含未決點 |
| D10 | 延遲 | 分段 e2e 預算：MIDI-in→事件 ≤1 ms；排程→合成 ≤1 ms；緩衝 ≤8 ms ⇒ 名目 ≤10 ms，p99 ≤16 ms，上限 20 ms。**這些是 M0 的測試台假說**，不是目標；先校準 MPK 自身的延遲 | 待校準假說 |
| D11 | v1 指標 | 3 個：節奏、旋律、曲目總數（C16 schema 作為參考；細部統計在第 2 階段） | 建議 |
| D12 | pipe PoC | **取消**（D2=原生，消除了熱路徑中的第二個程序）。Laravel↔Rust 契約縮減為 2 個版本化 HTTP JSON 端點：(1) 取得目錄/設定檔，(2) 練習結束時傳送會話事實（冪等，以 session_id 去重） | 已解決 |
| D13 | timeBeginPeriod | 配對 A/B（60 秒 ON vs OFF，同一機器/負載）；僅在 delta < 變異數 10% 時排除（C9 證據：Synthesia 使用它） | 可核准的協定 |
| D14 | 最低硬體 | **XXX**（Maintainer 的個人資訊；僅影響校準，不影響架構） | XXX |

## 建議架構（摘要——細節見 02）
Rust 工作區：`rp-core`（MidiEvent + 音符/踏板狀態 + evaluator + trait Clock）、`rp-midi`（trait MidiBackend + midir + loopback）、`rp-synth`（trait SynthEngine + FluidSynth-DLL + headless/null）、`rp-render`（場景以資料描述 → 可離屏測試；egui 僅負責繪製）、`rp-app`（視窗）。Laravel：目錄、設定檔、進度（SQL 為權威真值來源）。離線：本地 APPEND-ONLY 原始事實佇列 + 回線後同步（**無**讀取快取，**無**第二真值來源——DA 2 的裁決）。

## 本輪分歧（經共識解決）
- **X1（核心）**：oxisynth vs TinySoundFont vs FluidSynth —— 解決：FluidSynth-DLL，oxisynth 附條件於 T5，TinySoundFont 淘汰。
- X7：以未驗證價格否決 BASS —— 重新分類：非商業 v1 法律上可行，為**策略性**否決（非法律）。最終決策：XXX。
- X5/X6：local-first 被批判排除。

## 路線圖（摘要——細節見 08）
M0（裸機上的 MPK + Clock，校準）→ M1（螢幕鍵盤）→ M2（FluidSynth+SF2 發聲）→ M3（落下音符；**預先寫定渲染淘汰準則**）→ M4（旋律 + evaluator）→ M5（Laravel：目錄 + 事實 + 進度）。

## 總消耗
REA MCP 呼叫：0。子代理：4（全為 GLM-5.3 Flash）。官方 webfetch/websearch：由子代理執行（相依性矩陣）。時長：約 45 分鐘（上限 60）。Tokens：內部不可量測。

文件：00-summary.md、01-technical-decisions.md、02-proposed-architecture.md、03-dependency-matrix.md、04-risk-register.md、05-testing-strategy.md、06-benchmark-strategy.md、07-infrastructure.md、08-development-roadmap.md、09-maintainer-approval.md。
子代理調查與辯論。協調者彙整。Maintainer 核准。STOP。
— OpenCode — GLM-5.3 Flash
