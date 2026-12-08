> **語言：** [Français](../../../fr/research/synthesia/01-midi.md) · [Português (BR)](../../../pt-BR/research/synthesia/01-midi.md) · [English (US)](../../../en-US/research/synthesia/01-midi.md) · **繁體中文**

# RECON 008 —— Synthesia 10.9 的 MIDI 子系統

來源：靜態分析（REA 7.0.0）+ 本地 ASCII 字串（唯讀）+ 公開文件。
目標：`_ref\Synthesia\win10-midi.dll` 與 `Synthesia.exe`（唯讀；未執行任何東西）。

## win10-midi.dll —— WinRT MIDI 包裝器

- SHA-256 `971e15ee5d21460334accffa11f100be46cce3eee6416e68b014da3a7681ac37`，145,400 位元組（RECON 004）。
- PE32+ amd64。以 C++/CX 編譯（自 `vccorlib140.DLL` 匯入：`Platform::Object`、`Platform::Heap`、`__abi_WinRTraise*`）。
- 11 個匯出，Synthesia 的內部 API（ev_e208f85eb4a8ca51eaffc5de916378622992499119c7fc52fc86c0321555afb5）：
  `winrt_initialize_midi`、`winrt_open_midi_in_port`、`winrt_open_midi_out_port`、
  `winrt_midi_out_port_send`、`winrt_midi_out_reset`、`winrt_midi_port_count`、`winrt_midi_port_name`、
  `winrt_midi_port_is_bluetooth`、`winrt_free_midi`、`winrt_free_midi_in_port`、`winrt_free_midi_out_port`。
- 匯入（ev_941667e66d8a7f88e13fec257cd97e34a39c1e207b279cef272a867c783be4be，完整涵蓋）：
  - `RoInitialize`/`RoUninitialize` + WinRT 字串 API（`WindowsCreateString` 等）→ 使用
    Windows Runtime MIDI API（平台上為 `Windows.Media.Midi` 命名空間；確切命名空間
    **無法**靜態觀察 —— 見限制）。
  - `CFGMGR32.dll`：`CM_Get_DevNode_PropertyW`、`CM_Get_Parent`、`CM_Locate_DevNodeW` —— 裝置
    樹走訪（假說：埠的藍牙分類，與匯出 `winrt_midi_port_is_bluetooth` 一致）。
  - `ole32.dll`：`CoCreateFreeThreadedMarshaler`、`CoGetContextToken` —— 跨執行緒的敏捷 callback。
  - `MSVCP140.dll`：PPL/Concurrency（非同步任務）、mutex/condvar。
  - KERNEL32：`CreateEventW`、`SetEvent`、`ResetEvent`、SRW 鎖、`QueryPerformanceCounter`。
- 靜態匯入中未見對 WinRT MIDI 伺服器的呼叫（經 `RoGetActivationFactory`/`RoActivateInstance`
  於執行期解析的啟用 —— 未觀察）。

## Synthesia.exe —— 三個 MIDI backend

依靜態匯入（ev_57d087cb47a85efa441274250a6be36b629d8442f0d2448dedc8a5c9f37ba7b2）與
字串掃描（RECON 008）：

1. **傳統 WINMM** —— 21 個 `midiIn*`/`midiOut*` 函式靜態匯入
   （Open/Close/AddBuffer/Start/Stop/Reset/GetNumDevs/GetDevCapsW/Prepare/Unprepare、
   ShortMsg/LongMsg）+ `timeBeginPeriod`/`timeEndPeriod`。
2. **WinRT（Windows 10 MIDI）** —— 上方的 `win10-midi.dll` 包裝器（動態載入）。
3. **BASS** —— 事件導向 BASSMIDI 的 MIDI 串流供合成
   （字串 `MidiCommOutBass`、`BASS_MIDI_StreamEvents`、`BASS_MIDI_StreamEvent`）。

以字串形式找到的內部類別名稱：`MidiComm`、`MidiCommIn`、`MidiCommOut`、
`MidiCommInWindows`、`MidiCommOutWindows`、`MidiCommOutBass`、`MidiCommDescription`、`MidiState`、
`MidiTrack`、`MidiEvent`、`MidiChannel`、`MidiMarkers`。

## 裝置探索

- `Synthesia.exe` 匯入 `SETUPAPI.dll`（`SetupDiGetClassDevsA`、`SetupDiEnumDeviceInterfaces`、
  `SetupDiGetInterfaceDetailA`、`SetupDiEnumDeviceInfo`、`SetupDiGetDeviceRegistryPropertyA`、
  `SetupDiDestroyDeviceInfoList`）—— 裝置介面列舉（MIDI/USB-MIDI 的標準做法）。
- `win10-midi.dll` 對 WinRT 埠使用 `CFGMGR32`（devnode 屬性/父節點）。

## 音符事件、velocity 與踏板

- **函式庫能力（un4seen 官方文件 + 匯出）**：BASSMIDI 經 `BASS_MIDI_StreamEvents`/`BASS_MIDI_StreamEvent`
  支援完整 MIDI 事件（note-on/off、velocity、CC —— 含踏板、經 `BASS_MIDI_StreamGetMarks` 的歌詞標記）。
- **Synthesia 的使用**：字串證明 `BASS_MIDI_StreamEvents` 與 `BASS_MIDI_StreamEvent` 於執行期解析。
  確切的 note→event 對映（踏板的 CC 64/67 等）在無反編譯下**不可**觀察 —— 登錄為缺口。

## 限制

- PE 匯入不證明執行期的連結與可達性（已聲明的證據限制）。
- 包裝器使用的確切 WinRT 命名空間未確認。
- 函式的使用語義（誰在何時呼叫什麼）需要反編譯 —— 不在本階段範圍。
