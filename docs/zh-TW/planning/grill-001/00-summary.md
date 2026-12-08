> **語言：** [Français](../../../fr/planning/grill-001/00-summary.md) · [Português (BR)](../../../pt-BR/planning/grill-001/00-summary.md) · [English (US)](../../../en-US/planning/grill-001/00-summary.md) · **繁體中文**

# GRILL 001 — 綜合摘要

日期：2026-12-04｜協調者：OpenCode — GLM-5.3 Flash｜模型：100% `opencode-go/glm-5.3-flash`（已透過 `opencode.models` 目錄驗證，狀態「active」；無 fallback）。

## 參與者
MIDI Engineer、Audio Engineer、Graphics Engineer、Software Architect、Performance Engineer（子代理 `general`，全為 GLM-5.3 Flash）+ Devil's Advocate（批判會議）+ 協調者。所有人皆在提出建議前研讀 `docs/research/synthesia/`（RECON 001–009）。

## 實際 MIDI 驗證（於委派前執行 — Windows 11 24H2）
- AKAI MPK Mini Mk II：USB `VID_09E8&PID_0045`（介面 MI_01），狀態 OK，Microsoft USB MIDI class-compliant 驅動程式。
- Windows MIDI Services（MIDI 2.0/WinRT）在主機上啟用（MidiEndpoint 端點 + 2 個 MMDEVAPI 端點）。
- WinMM：1 個 IN（「MPK Mini Mk II」）、2 個 OUT（「Microsoft GS Wavetable Synth」、「MPK Mini Mk II」）。
- 接收事件的能力：輸入埠存在且已啟用。實體按鍵測試需要 Maintainer 參與——本次會議不必要。

## 技術共識（經批判倖存）
1. **職責分離**：Laravel = 目錄、設定檔、進度、統計、Web API；Rust = 即時（MIDI、合成、時脈、渲染、評分）與無 PHP 的熱路徑（音訊路徑禁止 GC；以冪等佇列通訊）。
2. **單一 MIDI 事件契約**（`MidiEvent`）+ backend trait + 測試用 loopback backend；音符/踏板狀態機位於事件契約之上（源自批判的修正——「和弦」不是時間上的合併）。
3. **時鐘**：可注入的單調時鐘（QPC 型）負責下指令；音訊串流位置只校正（不下指令）——以證據決議（C15；doc 07 的缺口 3）。
4. **事件驅動合成**：SF2/SF3、可替換的內建合成器、優雅降級與版本控制（version gate，概念 C13）。
5. **分層渲染 + 時間剔除 + 批次處理**；文字快取；目錄離開影格路徑（公開教訓 10.9/10.8）；60 fps 條件式 VSync + 備援。
6. **可測試性**：可注入時鐘、MIDI loopback、離屏渲染引擎、headless 合成器。
7. **v1 反複雜度裁剪**：1 個 MIDI backend、合成器 fail-fast、1 個 SF2、不做藍牙/網路/MIDI 2.0、3–4 個 profile 指標。
8. **基準測試**：Windows 裸機 + 實體 MIDI 量測延遲；Docker 4/6 GB 僅用於吞吐與記憶體。

## 分歧（未解決——見 07-open-decisions.md）
- 64 vs 128 聲部；v1 用 WinRT 還是 WINMM（T1）；`tick_µs` 還是串流位置作為錨點（T3）；原生視窗 vs Web 遊玩（T8，阻塞邊界）；「音訊作為真值來源」（被批判降級為假說）。

## 架構建議（彙整）
Rust 模組：`midi-input`、`sequencer`（trait Clock）、`synth-out`、`evaluator` → 聚合事實 → Laravel `progress`。Rust facade 指令數精簡；IPC 以 pipe/二進位，凍結前先做延遲 PoC；v1 排除 gRPC/FFI（視 T8 而定）。

## 風險與阻礙
- **法律風險**：oxisynth 授權未驗證（T5）——阻塞合成引擎選擇（D3）。
- **BASS**：付費商業授權——很可能否決（視 D1 而定）。
- **延遲目標**：沒有裸機測試台，只是願望（D5）。
- **Laravel↔Rust 邊界**：被 T8 阻塞（D2）。
- Synthesia 知識缺口（渲染迴圈、evaluator、內部音樂時鐘）——doc 07/00。

## 需要 Maintainer 核准的決策
07-open-decisions.md 中的 D1–D14（4 項阻塞：D1 是否商業授權？、D2 UI 原生/Web？、D3 驗證授權後的合成引擎、D4 v1 的 MIDI backend、D5 測試台）。

## 會議總消耗
- REA MCP 呼叫：**0**（本會話未使用 REA；1 次 `opencode.models` 呼叫驗證模型——不計入 REA）。
- 子代理：6（5 專家 + 1 Devil's Advocate），全為 GLM-5.3 Flash。
- 本機工具（唯讀）：Get-PnpDevice/registry（MIDI）、Add-Type winmm（埠列舉，唯讀）、撰寫 8 份文件。
- 時間：約 50 分鐘（上限 60）。Tokens：內部不可量測（按呼叫/子代理計）。
- 未重複 RECON 009 的債（~74/60 呼叫）：本會話消耗零次 REA 呼叫。

## 產出文件（docs/planning/grill-001/）
00-summary.md | 01-midi.md | 02-audio.md | 03-graphics.md | 04-architecture.md | 05-performance.md | 06-critical-review.md | 07-open-decisions.md

子代理提案。協調者彙整。Maintainer 決策。
STOP —— 等待 Maintainer。
— OpenCode — GLM-5.3 Flash
