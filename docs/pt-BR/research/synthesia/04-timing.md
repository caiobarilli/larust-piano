> **Idioma:** [Français](../../../fr/research/synthesia/04-timing.md) · **Português (BR)** · [English (US)](../../../en-US/research/synthesia/04-timing.md) · [繁體中文](../../../zh-TW/research/synthesia/04-timing.md)

# RECON 008 — Gerenciamento temporal do Synthesia 10.9

Fontes: import estático do Synthesia.exe (ev_57d087cb…) e do win10-midi.dll
(ev_941667e66d8a7f88e13fec257cd97e34a39c1e207b279cef272a867c783be4be), docs oficiais BASS, strings locais.

## Relógios de alta precisão (CONFIRMADO por imports)

- KERNEL32: `QueryPerformanceCounter`, `QueryPerformanceFrequency` (relógio monotônico de alta
  resolução), `GetTickCount`, `GetTickCount64`, `GetSystemTimeAsFileTime`.
- WINMM: `timeBeginPeriod`/`timeEndPeriod` — resolução de timer do sistema elevada (típico para
  agendamento de MIDI/áudio em tempo real).
- MSVCP140 (via win10-midi.dll): `_Query_perf_counter`, `_Query_perf_frequency`, `_Xtime_get_ticks`
  (Concurrency PPL usa o mesmo relógio).

## Agendamento e velocidade (CONFIRMADO por API disponível; semântica NÃO observada)

- `BASS_MIDI_StreamCreate` + `BASS_MIDI_StreamEvents`/`BASS_MIDI_StreamEvent`: eventos MIDI
  injetados em posições de tempo do stream — a reprodução controla-se por posição de stream.
- `BASS_ChannelSetPosition`, `BASS_ChannelSetAttribute`, `BASS_ChannelSlideAttribute` (exports do
  bass.dll): mecanismos de seek/tempo/velocidade do BASS.
- `BASS_ChannelSetSync`: gatilhos sincronizados à posição do stream (high precision sync,
  docs oficiais) — o Synthesia resolve esse símbolo (strings), uso específico não observado.
- Site oficial (melody practice): "Synthesia waits for you to play the correct note before moving
  on" — a espera por nota é um comportamento documentado de agendamento controlado por entrada.

## Sincronização áudio ↔ MIDI ↔ interface

- **CONFIRMADO (nível de primitiva)**: QPC/QPF no processo principal e no wrapper MIDI;
  `timeBeginPeriod`; eventos Win32 (`CreateEventW`/`SetEvent`/`WaitForSingleObject`); condvars e
  SRW locks. RECON 009: wrapper FUN_140068c80 + usos diretos FUN_14038f360/FUN_14039406c
  (ev_4e5888a6…); VSync via WGL_EXT_swap_control (ev_9d964284…).
- **NÃO OBSERVADO**: como o relógio musical é derivado (QPC puro? posição do canal BASS? mix dos
  dois), onde roda o mixer (thread de áudio do BASS interna), e como a UI amostra o tempo musical.
  Exige descompilação — lacuna registrada.
