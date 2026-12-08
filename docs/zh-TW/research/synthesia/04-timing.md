> **語言：** [Français](../../../fr/research/synthesia/04-timing.md) · [Português (BR)](../../../pt-BR/research/synthesia/04-timing.md) · [English (US)](../../../en-US/research/synthesia/04-timing.md) · **繁體中文**

# RECON 008 —— Synthesia 10.9 的時間管理

來源：Synthesia.exe（ev_57d087cb…）與 win10-midi.dll（ev_941667e66d8a7f88e13fec257cd97e34a39c1e207b279cef272a867c783be4be）
的靜態匯入、BASS 官方文件、本地字串。

## 高精度的時鐘（由匯入確認）

- KERNEL32：`QueryPerformanceCounter`、`QueryPerformanceFrequency`（高解析度單調時鐘）、
  `GetTickCount`、`GetTickCount64`、`GetSystemTimeAsFileTime`。
- WINMM：`timeBeginPeriod`/`timeEndPeriod` —— 提升系統計時器解析度（即時 MIDI/音訊排程的典型做法）。
- MSVCP140（經 win10-midi.dll）：`_Query_perf_counter`、`_Query_perf_frequency`、`_Xtime_get_ticks`
  （Concurrency PPL 使用同一時鐘）。

## 排程與速度（由可用 API 確認；語義**未**觀察）

- `BASS_MIDI_StreamCreate` + `BASS_MIDI_StreamEvents`/`BASS_MIDI_StreamEvent`：MIDI 事件注入到
  串流的時間位置 —— 播放由串流內位置驅動。
- `BASS_ChannelSetPosition`、`BASS_ChannelSetAttribute`、`BASS_ChannelSlideAttribute`（bass.dll 匯出）：
  BASS 的搜尋/tempo/速度機制。
- `BASS_ChannelSetSync`：同步於串流位置的觸發器（高精度 sync，官方文件）—— Synthesia 解析此符號
  （字串），具體用法未觀察。
- 官方網站（melody practice）：「Synthesia waits for you to play the correct note before moving on」
  —— 等待音符是已文件化的輸入驅動排程行為。

## 音訊 ↔ MIDI ↔ 介面同步

- **已確認（原語層級）**：主程序與 MIDI 包裝器中的 QPC/QPF；`timeBeginPeriod`；Win32 事件
  （`CreateEventW`/`SetEvent`/`WaitForSingleObject`）；條件變數與 SRW 鎖。RECON 009：包裝器
  FUN_140068c80 + 直接使用 FUN_14038f360/FUN_14039406c（ev_4e5888a6…）；經 WGL_EXT_swap_control 的 VSync
  （ev_9d964284…）。
- **未觀察**：音樂時鐘如何推導（純 QPC？BASS 通道位置？兩者結合？）、混音器在哪執行（BASS 內部
  音訊執行緒）、介面如何取樣音樂時間。需要反編譯 —— 已登錄為缺口。
