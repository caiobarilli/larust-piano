> **語言：** [Français](../../../fr/planning/grill-001/02-audio.md) · [Português (BR)](../../../pt-BR/planning/grill-001/02-audio.md) · [English (US)](../../../en-US/planning/grill-001/02-audio.md) · **繁體中文**

# GRILL 001 — Audio Engineer（提案）

狀態：提案（非決策）。證據：docs 02、04、05、08、00。

## 提案
1. **三個解耦模組組成的音樂引擎**：(a) 帶時間戳的 MIDI 事件佇列；(b) 以 SF2/SF3 soundfont 為導向的合成器；(c) 帶緩衝回呼的輸出 backend。呼應 Synthesia 的模式（`BASS_MIDI_StreamCreate` + `StreamEvents`/`StreamEvent` —— 事件驅動合成，而非檔案驅動）。
2. **選擇函式庫前的準則**（決策 = Maintainer）：授權（商業？GPL？）、callback 延遲穩定性、Win/Mac/Linux 可攜性、Rust 成熟度、維護成本。
   - 依特性的候選（尚未決策）：**oxisynth**（FluidSynth 的 Rust fork）、**FluidSynth via FFI**（LGPL）、**TinySoundFont**（C，MIT，via FFI）、自研合成；輸出：**CPAL**（WASAPI/CoreAudio/ALSA/ASIO）或直接 WASAPI。
   - **BASS+BASSMIDI via FFI** = Synthesia 復刻，但為付費商業授權（doc 00）——商業用途下大概率否決。
3. **具優雅降級的內建合成器**（教訓 C13）：版本化初始化 → 失敗 ⇒ 應用程式在無內部音訊的情況下繼續（外部 MIDI 保持有效），等效訊息；明確的版本控制（Synthesia 拒絕 BASSMIDI ≤ 2.4.14）；逐步訊息的串聯備援（找不到程式庫 / 缺少符號 / 版本錯誤）。
4. **Clock**：共用單一單調時鐘（Rust `Instant` = Windows 的 QPC）；事件以串流位置注入；若排程落在音訊回呼執行緒內，`timeBeginPeriod` 可能不需要（假說）。
5. **起始數值目標**（待校準的提案）：note→sound ≤ 10 ms（輸出緩衝 ~5–10 ms）；callback 抖動 < 1 ms；複音 ≥ 128 聲部（假說）；渲染/UI 與音訊在不同執行緒（Synthesia 模型 doc 05）。

## 證據
- 事件驅動合成 + SF2/SF3 + `FontInitUser`（可自訂 soundfont）：doc 02。
- 降級 + 版本關卡：doc 08/C13（MidiComm_bass 的鏈）。
- 共用 QPC / `timeBeginPeriod` / 執行緒優先級：docs 04–05（能力已確認；語義未觀察）。

## 風險
- BASS 是唯一「證據完整」的合成器；Rust 候選行為會不同（假說）。
- 延遲 ≤ 10 ms 可能需要獨佔 backend（WASAPI）——可能與其他應用衝突。
- TinySoundFont 的合成品質可能低於 FluidSynth/BASSMIDI（假說）。

## 給 Maintainer 的問題
1. 產品會商業化嗎？（排除/允許 BASS 並制約所有授權）
2. 需要使用者自備 soundfont，還是應用程式內建自己的 soundfont？
3. 目標延遲：10 ms 或更低（在 Windows 下意味獨佔 backend）？
