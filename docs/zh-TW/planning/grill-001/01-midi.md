> **語言：** [Français](../../../fr/planning/grill-001/01-midi.md) · [Português (BR)](../../../pt-BR/planning/grill-001/01-midi.md) · [English (US)](../../../en-US/planning/grill-001/01-midi.md) · **繁體中文**

# GRILL 001 — MIDI Engineer（提案）

狀態：提案（非決策）。證據：docs/research/synthesia/01-midi.md、07-architecture-map.md、08-deep-analysis-recon009.md；實際 MIDI 驗證（Win11 24H2）。

## 實際 MIDI 驗證（協調者確認）
- AKAI MPK Mini Mk II：USB `VID_09E8&PID_0045` 介面 MI_01，狀態 OK，Microsoft USB MIDI class-compliant 驅動程式（版本 10.0.26100.x）。
- Windows MIDI Services（MIDI 2.0/WinRT）啟用：端點 `MidiEndpoint`「MPK Mini Mk II」（`SWD\MIDISRV\MIDIU_KSA_…`）+ 2 個 MMDEVAPI 端點。
- WinMM：1 個 IN 埠（「MPK Mini Mk II」）、2 個 OUT 埠（「Microsoft GS Wavetable Synth」、「MPK Mini Mk II」）。
- 接收事件的能力：輸入埠存在；實體按鍵測試取決於 Maintainer。

## 提案
1. **乾淨的抽象層（Rust trait）** `MidiBackend`：`enumerate()`、`open_in(id)`、`open_out(id)`、`poll()`/callback、`send()`、`close()`；穩定識別（VID/PID+介面）以持久化選擇；契約中只有一種 `MidiEvent` 類型——backend 只負責轉換。
2. **依特性區分多 backend，執行期 fallback**（呼應 Synthesia 的 3 個 backend——doc 01）：
   - WINMM（`midiIn*/midiOut*`）：callback 延遲低、API 穩定、`timeBeginPeriod` 同步；舊式 C API、重入 callback。
   - WinRT（`MidiEndpoint`）：豐富的探索、未來 MIDI 2.0；主機上 MIDI Services 已啟用。
   - 跨平台（候選：`midir` 型綁定或自製包裝）：若 macOS/Linux 進入範圍則必需。
   - 內部合成：MIDI-in 事件同時餵入音訊引擎（等同 `MidiCommOutBass`）。
   - 選擇準則：實測延遲、unsafe 用量、維護性、熱插拔、授權、真實 MIDI 2.0。
3. **極簡事件模型**：`MidiEvent { tick_µs: u64, channel: u8, kind }`，`kind ∈ {NoteOn{note,velocity}, NoteOff{note}, Control{cc,value}, ProgramChange{program}}`。和弦 = 同時的 NoteOn（無「和弦」類型）；踏板 = 原始 CC 64/66/67 + 輔助函式。

## 論據 + 證據
- Synthesia 採用相同設計：3 個 backend 位於 `MidiComm/In/Out/OutWindows/OutBass` 之後（doc 01/07）。
- Synthesia 的 WinRT 包裝僅暴露窄介面（`winrt_open_midi_in_port`、`port_count`、`port_is_bluetooth`）——精簡的埠契約即可；探索（SETUPAPI/CFGMGR32）與埠分離（doc 07 流程 1）。
- CC 進入 BASSMIDI 的事件路徑（doc 02）——踏板經由同一事件通道。
- QPC 時脈在主機與包裝之間共用（doc 08，C15）——時間戳放在事件中，而非 backend 中。

## 風險
- WINMM 與 WinRT 的 callback 延遲（不同執行緒）：選擇前先量測（假設：差異 < 10 ms 且無影響）。
- 熱插拔：無證據顯示 Synthesia 如何處理；提案在錯誤時重新列舉。
- Rust MIDI 函式庫：維護性與 unsafe 程式碼差異大；乾淨的 WINMM 綁定仍然輕量（約 10 個函式）。

## 可預期的分歧
- v1 用 1 個 backend（WINMM）vs Synthesia 的 3 個（每個 backend 都有測試成本）。
- MIDI 2.0（UMP）必要嗎？Synthesia 端無證據；MPK 是 1.0。

## 給 Maintainer 的問題
1. macOS/Linux 是否在 v1 範圍內？
2. backend 故障應該靜默還是在 UI 中可見？
3. 發光鍵盤（MIDI-out）是否進入 v1？
