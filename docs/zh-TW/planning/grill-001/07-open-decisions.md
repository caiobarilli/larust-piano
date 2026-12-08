> **語言：** [Français](../../../fr/planning/grill-001/07-open-decisions.md) · [Português (BR)](../../../pt-BR/planning/grill-001/07-open-decisions.md) · [English (US)](../../../en-US/planning/grill-001/07-open-decisions.md) · **繁體中文**

# GRILL 001 — 未決事項（呈給 Maintainer）

本次會議（受限制）未做出任何最終架構決策。依優先順序列出。

## 阻塞（在任何實作前必須裁定）

| # | 決策 | 選項 | 桌面建議 | 解決？ |
|---|---|---|---|---|
| D1 | **產品商業化？** | 商業 / 非商業 / 未定 | 制約所有引擎的授權（BASS 付費；FluidSynth LGPL；oxisynth LGPL？） | 待決 |
| D2 | **遊戲 UI：Rust 原生視窗或 Web？** | 原生 / web / 混合 | 批判：若 web，「Rust facade」變成正式協定——需文件化 | 待決（阻塞 Laravel↔Rust 邊界） |
| D3 | **合成引擎** | BASS (FFI) / oxisynth / FluidSynth FFI / TinySoundFont / 自研 | 但在此之前：**驗證 oxisynth 的真實授權**（T5，法律風險） | 待決（視 D1 而定） |
| D4 | **v1 的 MIDI backend** | WINMM / WinRT / 跨平台 | 批判裁定 WINMM 基座一致；Synthesia 在 trait 後維護 3 個 | 待決 |
| D5 | **基準測試台** | Windows 裸機（延遲）+ Docker 4/6 GB（僅吞吐/記憶體） | 批判後共識：延遲**不**在 Docker 中量測 | 待決 |

## 重要（定義 v1 範圍）

| # | 決策 | 原始問題 |
|---|---|---|
| D6 | macOS/Linux 在 v1 範圍內嗎？ | MIDI Eng / Graphics |
| D7 | MVP 內含標籤/樂譜？ | Graphics |
| D8 | v1 內含發光鍵盤（MIDI-out）？ | MIDI Eng（Synthesia 有 `MidiCommOutWindows`） |
| D9 | 使用者 soundfont = 必要？或內建 SF2？ | Audio Eng |
| D10 | e2e 目標延遲：10 ms 或更低（獨佔 backend）？ | Audio/Perf |
| D11 | v1 的 profile 指標（建議 3–4：節奏/旋律/總分） | Architect（C16 照亮 schema） |
| D12 | 凍結前接受實測延遲的 IPC（pipe）PoC 嗎？ | Architect/Perf |
| D13 | `timeBeginPeriod`：先量測再排除？ | 批判 T6（C9 = 使用證據） |
| D14 | 目標最低硬體？ | Perf Eng |

## 阻礙決策的知識缺口
- Synthesia 音樂時鐘的語義（doc 07 缺口 3）——我們採用的選擇：QPC 下指令，串流校正。
- 音訊作為「真值來源」的使用——已被駁為證據，僅存為假說。
- oxisynth 的授權/出處——本會議**未**驗證（無人打開儲存庫）。
- BASSMIDI 在目標硬體上的真實同時聲部數——無量測。
- Synthesia 的裝置熱插拔處理——無證據。

## 待辦調查主題（後續 Grill Sessions）
1. 用 MPK 做實體 MIDI→聲音基準（需要 Maintainer 參與按鍵）。
2. 合成候選的授權驗證（D3）。
3. 帶 doc 05 目標的 IPC（D12）PoC。
4. Synthesia 定向評估：預期×實際比較（`evaluator`）——反編譯授權等待新會話。
