> **語言：** [Français](../../../fr/research/synthesia/07-architecture-map.md) · [Português (BR)](../../../pt-BR/research/synthesia/07-architecture-map.md) · [English (US)](../../../en-US/research/synthesia/07-architecture-map.md) · **繁體中文**

# RECON 008 —— Synthesia 10.9 的架構地圖（有證據支持）

僅靜態分析。所列流程依據引用的證據；屬推論者均已標註。

## 子系統與職責

| 子系統 | 元件 | 證據 |
|---|---|---|
| 視窗/UI 輸入 | USER32（視窗、DPI、觸控、鍵盤、SendInput） | ev_57d087cb… |
| 渲染 | OPENGL32/wgl* + GDI32 + gdiplus（2D/文字） | ev_57d087cb…；字串 `wglSwap` |
| MIDI-in（硬體） | WINMM midiIn* + WinRT 包裝器 `win10-midi.dll` | ev_57d087cb…；ev_941667e6…；ev_e208f85e… |
| 裝置探索 | SETUPAPI（SetupDi*）+ CFGMGR32（devnode） | ev_57d087cb…；ev_941667e6… |
| 內部音樂模型 | 字串 `MidiComm{In,Out}{,Windows,Bass}`、`MidiState/Track/Event/Channel/Markers` | RECON 008 字串掃描 |
| 合成 | BASSMIDI：StreamCreate/Events/Event、FontInit(User)/Load/Compact/SetVolume | RECON 008 字串；ev_8cbb555d… |
| 音訊輸出 | BASS：Init/Free/Pause、ChannelPlay/SetSync/SetAttribute | RECON 008 字串；ev_3946d7f1… |
| MIDI-out（硬體） | WINMM midiOut*（含 ShortMsg/LongMsg）+ `MidiCommOutWindows` | ev_57d087cb…；字串 |
| 網路/商店 | WINHTTP（10 函式）、WININET、WS2_32（序數 8/9/14/15） | ev_57d087cb… |
| 可靠性 | dbghelp `MiniDumpWriteDump` | ev_57d087cb… |
| 並行 | 執行緒、threadpool、SRW/condvars、PPL（win10-midi） | ev_57d087cb…；ev_941667e6… |

## 有證據支持的資料流程
1. **探索 → 開啟**：SetupDi/CM_* → 埠列舉 → `midiInGetNumDevs/Open`（WINMM）
   或 `winrt_midi_port_count`/`winrt_open_midi_in_port`（WinRT）。
2. **輸入 → 模型**：埠事件（WINMM 的 `midiInAddBuffer`/`ShortMsg`；WinRT 包裝器的 callbacks）
   → `MidiCommIn` → `MidiState`/`MidiTrack`/`MidiEvent`。
3. **播放 → 合成**：音樂模型 → `MidiCommOutBass` → `BASS_MIDI_StreamEvents`/`StreamEvent` →
   soundfont（FontInit/Load）→ BASS 串流 → 輸出（BASS_ChannelPlay）。
4. **播放 → 硬體**：`MidiCommOutWindows` → `midiOutShortMsg`/`midiOutLongMsg`
   （例如發光鍵盤 —— 公開文件）。
5. **UI**：GL 渲染迴圈（`wglSwap`）由音樂時間驅動（QPC + 通道位置
   —— 具體連結**未**觀察）。
6. **網路**：WinHTTP/WS2_32（角色未知 —— 可能是更新/商店；**未**驗證）。

## 元件間相依
- `bassmidi.dll` → `bass.dll`（單一函式靜態匯入：`BASS_FXReset`；主要整合經附加元件契約
  `BASSplugin` —— 已聲明的假說）。
- `win10-midi.dll` → WinRT（RoInitialize）、CFGMGR32、ole32、PPL。
- `Synthesia.exe` → 所有本地 DLL 以動態載入（`LoadLibrary*` + `GetProcAddress`），
  匯入表中的系統 DLL 除外。

## 知識缺口（不以猜測填補）
1. 函式/類別的內部語義（需要反編譯 —— 本階段未授權）。
2. 確切的渲染管線（每層的 GL vs GDI+；shader；場景圖）。
3. 音樂時鐘的推導與 UI↔BASS 的耦合。
4. Synthesia 在 25 個字串之外使用的 BASS 函式（如 BASS_Update、BASS_SetVolume）。
5. 網路角色（WS2_32 序數、WinHTTP 端點）—— 已登錄、**未**檢視
   （範圍外且與商業啟用相切，後者依限制排除）。
6. 已安裝產品中 soundfonts 的位置/打包。
7. Notebook/進度統計的內部結構。
8. 樂譜繪製（MusicXML → 視覺；10.8 表示額外資訊尚未使用）。

## 開放假說（本階段未確認）
- H2（RECON 005）：WS2_32 序數 8/9/14/15 = WSAStartup/WSACleanup/gethostbyname/socket —— 未解。
- H3（RECON 005）：WinHTTP/WinINET = 自動更新 —— 未確認。
- H4：BASSMIDI 附加元件經 `BASS_PluginLoad`/`BASSplugin` 註冊 —— 合理機制，未觀察。
  （RECON 009：MidiComm_bass 載入器 —— C13 —— 按符號使用明確 GetProcAddress；外掛註冊本身
  未出現在分析中。H4 仍開放。）
