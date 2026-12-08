> **Langue :** **Français** · [Português (BR)](../../../pt-BR/research/synthesia/04-timing.md) · [English (US)](../../../en-US/research/synthesia/04-timing.md) · [繁體中文](../../../zh-TW/research/synthesia/04-timing.md)

# RECON 008 — Gestion temporelle de Synthesia 10.9

Sources : imports statiques de Synthesia.exe (ev_57d087cb…) et de win10-midi.dll
(ev_941667e66d8a7f88e13fec257cd97e34a39c1e207b279cef272a867c783be4be), documentation officielle BASS, chaînes locales.

## Horloges haute précision (CONFIRMÉ par les imports)

- KERNEL32 : `QueryPerformanceCounter`, `QueryPerformanceFrequency` (horloge monotone haute
  résolution), `GetTickCount`, `GetTickCount64`, `GetSystemTimeAsFileTime`.
- WINMM : `timeBeginPeriod`/`timeEndPeriod` — résolution du temporisateur système augmentée (typique pour
  l'ordonnancement MIDI/audio en temps réel).
- MSVCP140 (via win10-midi.dll) : `_Query_perf_counter`, `_Query_perf_frequency`, `_Xtime_get_ticks`
  (Concurrency PPL utilise la même horloge).

## Ordonnancement et vitesse (CONFIRMÉ par l'API disponible ; sémantique NON observée)

- `BASS_MIDI_StreamCreate` + `BASS_MIDI_StreamEvents`/`BASS_MIDI_StreamEvent` : événements MIDI
  injectés à des positions temporelles du flux — la lecture est pilotée par la position dans le flux.
- `BASS_ChannelSetPosition`, `BASS_ChannelSetAttribute`, `BASS_ChannelSlideAttribute` (exports de
  bass.dll) : mécanismes de recherche/tempo/vitesse de BASS.
- `BASS_ChannelSetSync` : déclencheurs synchronisés à la position du flux (high precision sync,
  documentation officielle) — Synthesia résout ce symbole (chaînes), usage spécifique non observé.
- Site officiel (melody practice) : « Synthesia waits for you to play the correct note before moving
  on » — l'attente d'une note est un comportement documenté d'ordonnancement piloté par l'entrée.

## Synchronisation audio ↔ MIDI ↔ interface

- **CONFIRMÉ (niveau des primitives)** : QPC/QPF dans le processus principal et dans le wrapper MIDI ;
  `timeBeginPeriod` ; événements Win32 (`CreateEventW`/`SetEvent`/`WaitForSingleObject`) ; variables de
  condition et verrous SRW. RECON 009 : wrapper FUN_140068c80 + utilisations directes FUN_14038f360/FUN_14039406c
  (ev_4e5888a6…) ; VSync via WGL_EXT_swap_control (ev_9d964284…).
- **NON OBSERVÉ** : comment l'horloge musicale est dérivée (QPC pur ? position du canal BASS ? combinaison des
  deux), où s'exécute le mixeur (thread audio interne de BASS) et comment l'interface échantillonne le temps
  musical. Exige une décompilation — lacune consignée.
