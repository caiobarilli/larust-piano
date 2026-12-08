> **語言：** [Français](../../../fr/research/synthesia/02-audio-engine.md) · [Português (BR)](../../../pt-BR/research/synthesia/02-audio-engine.md) · [English (US)](../../../en-US/research/synthesia/02-audio-engine.md) · **繁體中文**

# RECON 008 —— Synthesia 10.9 的音樂引擎（BASS / BASSMIDI）

來源：un4seen.com（官方文件）、REA target-free（匯入/匯出）、本地 ASCII 字串、
Synthesia 公開文件（readme.html，版本 10.9）。

## 職責

- `bass.dll` —— **BASS**（un4seen，2.4 家族；網站顯示 BASS 2.4.18.3）：音訊輸出、混音、
  串流（push/pull）、samples、解碼（WAV/AIFF/MP3/OGG + ACM）、可設定緩衝、
  32 位元浮點 DSP/FX、錄音、3D/EAX、附加元件系統。
- `bassmidi.dll` —— **BASSMIDI**（官方附加元件；網站顯示 2.4.16）：MIDI 播放與自訂事件序列、
  經 SF2/SFZ soundfonts 的合成（含 SF2PACK 與壓縮的 SF3）、MIDI IN。

## REA 證據

- `bass.dll`：160,288 位元組，SHA-256 `94ff6f6d935292b6664779b06ddd6a63db274c962dc15e18723f9a46c5529d4f`
  （= RECON 004）。最小匯入（ev_747da973ea61d2939d444ee8e4f37c47b45f05d078b61cdbd8b95a8f8e1d0020）：
  user32（MessageBoxA/wsprintfA）、kernel32（VirtualAlloc/VirtualProtect/VirtualFree、GetProcAddress）、
  MSACM32（`acmStreamOpen`）、WINMM（`mixerOpen`）、ole32（`CoInitialize`）、SHLWAPI、msvcrt。
  匯出：106 個（ev_3946d7f18ef984e21d9eb9763806528d790a5390d6bc76eed62c6265e9008f5d）—— 完整 BASS_* API。
- `bassmidi.dll`：80,064 位元組，SHA-256 `68d8ad5a5d2c84ada144424710a63241b35e3fe58191694ef9bf37e248e0fa98`
  （= RECON 004）。匯入（ev_87c19c11820145947c5b726f07e695fe915850505f6d262869b820f2378f1a65）：5 個 DLL、
  11 個函式 —— **僅 `BASS_FXReset` 自 bass.dll 靜態匯入**（對 RECON 007 提到廣泛「靜態連結」的修正）。
  匯出：41 個（ev_8cbb555df233247c3e7daf9d25c363d5e697a82354f212e6867916b5aaa4486c），其中 `BASSplugin` ——
  BASS 附加元件契約的進入點（主機載入經 bass.dll 匯出的 `BASS_PluginLoad`；該用法在此階段
  **無法**靜態觀察）。

## 假說 H1（RECON 005）—— 已確認；載入機制詳見 RECON 009

`Synthesia.exe` 以 ASCII 字串形式（本地唯讀掃描，RECON 008）包含恰好 25 個經 `GetProcAddress`
於執行期解析的 BASS/BASSMIDI 符號（KERNEL32 匯入已在 ev_57d087cb… 確認），以及字面值 `bassmidi`
（動態載入目標）。RECON 009 確認了載入器：FUN_140333e70 = `MidiComm_bass.cpp` —— LoadLibraryW(bass.dll)
→ GetProcAddress → LoadLibraryW(bassmidi.dll) → GetProcAddress → 版本檢查（期望 BASS；BASSMIDI > 2.4.14）
→ 優雅降級（「built-in synth unavailable」/「Disabling built-in synth」）——
見 docs/08-deep-analysis-recon009.md。

- 核心：`BASS_Init`、`BASS_Free`、`BASS_Start`、`BASS_Pause`、`BASS_GetConfig`、`BASS_SetConfig`、
  `BASS_GetInfo`、`BASS_GetVersion`、`BASS_ErrorGetCode`、`BASS_StreamFree`、`BASS_PluginFree`、
  `BASS_ChannelPlay`、`BASS_ChannelSetSync`、`BASS_ChannelSetAttribute`。
- MIDI/合成：`BASS_MIDI_GetVersion`、`BASS_MIDI_StreamCreate`、`BASS_MIDI_StreamEvents`、
  `BASS_MIDI_StreamEvent`、`BASS_MIDI_StreamSetFonts`、`BASS_MIDI_FontInit`、`BASS_MIDI_FontInitUser`、
  `BASS_MIDI_FontLoad`、`BASS_MIDI_FontFree`、`BASS_MIDI_FontSetVolume`、`BASS_MIDI_FontCompact`。

## 音樂播放、soundfonts、事件、緩衝

- 合成：MIDI 串流經 `BASS_MIDI_StreamCreate` 建立（不一定是 MIDI 檔案），事件以
  `BASS_MIDI_StreamEvents`/`BASS_MIDI_StreamEvent` 注入 —— 事件導向合成，非檔案導向。
- Soundfonts：Synthesia.exe 中的字串 `SoundFont`、`.sf2`、`.sf3`；readme.html 提及 SoundFont
  （4 次）。`BASS_MIDI_FontInitUser` 存在 = 支援自訂資料來源。內建 soundfonts 的實體位置
  **未**檢查（資源未擷取）。
- 緩衝/同步：BASS 的能力（BASS_Update/BASS_ChannelUpdate/BASS_ChannelSetSync、滑動屬性）
  已在 bass.dll 匯出中確認；Synthesia 在上述 25 個符號之外使用的函式在此階段仍為**未知**。

## 限制

- 不執行 `BASS_GetVersion`（禁止）即無法確認 BASS/BASSMIDI 的確切二進位版本。
- BASSplugin/PluginLoad 作為附加元件實際註冊途徑：假說（未觀察）。
- Synthesia 中 `BASS_MIDI_StreamSetFonts`/`BASS_ChannelSetAttribute` 參數的語義：
  未觀察（需要反編譯）。
