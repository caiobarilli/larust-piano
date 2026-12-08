> **Language:** [Français](../../../fr/research/synthesia/04-timing.md) · [Português (BR)](../../../pt-BR/research/synthesia/04-timing.md) · **English (US)** · [繁體中文](../../../zh-TW/research/synthesia/04-timing.md)

# RECON 008 — Synthesia 10.9 Time Management

Sources: static imports of Synthesia.exe (ev_57d087cb…) and win10-midi.dll
(ev_941667e66d8a7f88e13fec257cd97e34a39c1e207b279cef272a867c783be4be), official BASS docs, local strings.

## High-Precision Clocks (CONFIRMED by imports)

- KERNEL32: `QueryPerformanceCounter`, `QueryPerformanceFrequency` (high-resolution monotonic
  clock), `GetTickCount`, `GetTickCount64`, `GetSystemTimeAsFileTime`.
- WINMM: `timeBeginPeriod`/`timeEndPeriod` — elevated system timer resolution (typical for
  real-time MIDI/audio scheduling).
- MSVCP140 (via win10-midi.dll): `_Query_perf_counter`, `_Query_perf_frequency`, `_Xtime_get_ticks`
  (Concurrency PPL uses the same clock).

## Scheduling and Tempo (CONFIRMED by available API; semantics UNOBSERVED)

- `BASS_MIDI_StreamCreate` + `BASS_MIDI_StreamEvents`/`BASS_MIDI_StreamEvent`: MIDI events
  injected at stream time positions — playback is controlled by stream position.
- `BASS_ChannelSetPosition`, `BASS_ChannelSetAttribute`, `BASS_ChannelSlideAttribute` (bass.dll
  exports): BASS seek/tempo/speed mechanisms.
- `BASS_ChannelSetSync`: triggers synchronized to stream position (high-precision sync,
  official docs) — Synthesia resolves this symbol (strings), specific usage unobserved.
- Official website (melody practice): "Synthesia waits for you to play the correct note before moving
  on" — waiting for a note is a documented input-driven scheduling behavior.

## Audio ↔ MIDI ↔ UI Synchronization

- **CONFIRMED (primitive level)**: QPC/QPF in the main process and in the MIDI wrapper;
  `timeBeginPeriod`; Win32 events (`CreateEventW`/`SetEvent`/`WaitForSingleObject`); condvars and
  SRW locks. RECON 009: wrapper FUN_140068c80 + direct uses FUN_14038f360/FUN_14039406c
  (ev_4e5888a6…); VSync via WGL_EXT_swap_control (ev_9d964284…).
- **UNOBSERVED**: how the musical clock is derived (pure QPC? BASS channel position? mix of
  both), where the mixer runs (internal BASS audio thread), and how the UI samples musical time.
  Requires decompilation — gap recorded.
