> **Language:** [Français](../../../fr/research/synthesia/02-audio-engine.md) · [Português (BR)](../../../pt-BR/research/synthesia/02-audio-engine.md) · **English (US)** · [繁體中文](../../../zh-TW/research/synthesia/02-audio-engine.md)

# RECON 008 — Synthesia 10.9 Audio Engine (BASS / BASSMIDI)

Sources: un4seen.com (official docs), REA target-free (imports/exports), local ASCII strings,
public Synthesia documentation (readme.html, version 10.9).

## Responsibilities

- `bass.dll` — **BASS** (un4seen, 2.4 family; website lists BASS 2.4.18.3): audio output, mixing,
  streams (push/pull), samples, decoding (WAV/AIFF/MP3/OGG + ACM), configurable buffers,
  32-bit float DSP/FX, recording, 3D/EAX, add-on system.
- `bassmidi.dll` — **BASSMIDI** (official add-on; website lists 2.4.16): MIDI playback and custom
  event sequences, synthesis via SF2/SFZ soundfonts (including compressed SF2PACK and SF3),
  MIDI IN.

## REA Evidence

- `bass.dll`: 160,288 B, SHA-256 `94ff6f6d935292b6664779b06ddd6a63db274c962dc15e18723f9a46c5529d4f`
  (= RECON 004). Minimal imports (ev_747da973ea61d2939d444ee8e4f37c47b45f05d078b61cdbd8b95a8f8e1d0020):
  user32 (MessageBoxA/wsprintfA), kernel32 (VirtualAlloc/VirtualProtect/VirtualFree, GetProcAddress),
  MSACM32 (`acmStreamOpen`), WINMM (`mixerOpen`), ole32 (`CoInitialize`), SHLWAPI, msvcrt.
  Exports: 106 (ev_3946d7f18ef984e21d9eb9763806528d790a5390d6bc76eed62c6265e9008f5d) — full BASS_* API.
- `bassmidi.dll`: 80,064 B, SHA-256 `68d8ad5a5d2c84ada144424710a63241b35e3fe58191694ef9bf37e248e0fa98`
  (= RECON 004). Imports (ev_87c19c11820145947c5b726f07e695fe915850505f6d262869b820f2378f1a65): 5 DLLs,
  11 functions — **only `BASS_FXReset` is statically imported from bass.dll** (correction to RECON 007,
  which referred to a broad "static link"). Exports: 41 (ev_8cbb555df233247c3e7daf9d25c363d5e697a82354f212e6867916b5aaa4486c),
  including `BASSplugin` — entry point of the BASS add-on contract (host loading occurs via
  `BASS_PluginLoad`, exported by bass.dll; this usage is NOT statically observable in this phase).

## Hypothesis H1 (RECON 005) — CONFIRMED; Loading Mechanism Detailed in RECON 009

`Synthesia.exe` contains, as ASCII strings (local read-only scan, RECON 008), exactly 25
BASS/BASSMIDI symbols resolved at runtime via `GetProcAddress` (KERNEL32 imports confirmed in
ev_57d087cb…), plus the literal `bassmidi` (dynamic load target). RECON 009 confirmed the
loader: FUN_140333e70 = `MidiComm_bass.cpp` — LoadLibraryW(bass.dll) → GetProcAddress →
LoadLibraryW(bassmidi.dll) → GetProcAddress → version check (expected BASS; BASSMIDI > 2.4.14)
→ graceful degradation ("built-in synth unavailable" / "Disabling built-in synth") —
see docs/08-deep-analysis-recon009.md.

- Core: `BASS_Init`, `BASS_Free`, `BASS_Start`, `BASS_Pause`, `BASS_GetConfig`, `BASS_SetConfig`,
  `BASS_GetInfo`, `BASS_GetVersion`, `BASS_ErrorGetCode`, `BASS_StreamFree`, `BASS_PluginFree`,
  `BASS_ChannelPlay`, `BASS_ChannelSetSync`, `BASS_ChannelSetAttribute`.
- MIDI/synthesis: `BASS_MIDI_GetVersion`, `BASS_MIDI_StreamCreate`, `BASS_MIDI_StreamEvents`,
  `BASS_MIDI_StreamEvent`, `BASS_MIDI_StreamSetFonts`, `BASS_MIDI_FontInit`, `BASS_MIDI_FontInitUser`,
  `BASS_MIDI_FontLoad`, `BASS_MIDI_FontFree`, `BASS_MIDI_FontSetVolume`, `BASS_MIDI_FontCompact`.

## Music Playback, Soundfonts, Events, and Buffers

- Synthesis: MIDI stream created via `BASS_MIDI_StreamCreate` (not necessarily from a MIDI file) and
  events injected with `BASS_MIDI_StreamEvents`/`BASS_MIDI_StreamEvent` — event-driven synthesis,
  not file-driven.
- Soundfonts: strings `SoundFont`, `.sf2`, `.sf3` in Synthesia.exe; readme.html mentions SoundFont
  (4 occurrences). `BASS_MIDI_FontInitUser` present = support for custom data sources.
  Physical location of bundled soundfonts NOT investigated (resources not extracted).
- Buffers/synchronization: BASS capability (BASS_Update/BASS_ChannelUpdate/BASS_ChannelSetSync,
  sliding attributes) confirmed in bass.dll exports; which ones Synthesia uses beyond the 25
  symbols above is UNKNOWN in this phase.

## Limitations

- Exact binary version of BASS/BASSMIDI cannot be confirmed without calling `BASS_GetVersion` (prohibited).
- BASSplugin/PluginLoad mechanism as the actual add-on registration path: hypothesis (unobserved).
- Semantics of `BASS_MIDI_StreamSetFonts`/`BASS_ChannelSetAttribute` parameters in Synthesia:
  unobserved (requires decompilation).
