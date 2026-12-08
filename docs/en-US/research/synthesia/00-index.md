> **Language:** [Français](../../../fr/research/synthesia/00-index.md) · [Português (BR)](../../../pt-BR/research/synthesia/00-index.md) · **English (US)** · [繁體中文](../../../zh-TW/research/synthesia/00-index.md)

# Technical Dossier — Synthesia 10.9 (Knowledge Base for La Rust Piano)

RECON 001–009 | Updated: RECON 009 | Target: `_ref\Synthesia\` (static, read-only)
No proprietary code, extracted assets, or activation mechanisms are reproduced here.

## Documents

- [01-midi.md](01-midi.md) — win10-midi.dll (WinRT), WINMM, 3 MIDI backends, device discovery
- [02-audio-engine.md](02-audio-engine.md) — BASS/BASSMIDI, H1 CONFIRMED, soundfonts, events
- [03-graphics.md](03-graphics.md) — OpenGL/WGL + GDI+ + GDI32, .rsrc ~14 MB, FallingNotes
- [04-timing.md](04-timing.md) — QPC/QPF, timeBeginPeriod, event synchronization
- [05-concurrency.md](05-concurrency.md) — threads/pools/locks, memory, public bottlenecks
- [06-learning-experience.md](06-learning-experience.md) — practice modes (public docs)
- [07-architecture-map.md](07-architecture-map.md) — subsystem map, data flows, gaps
- [08-deep-analysis-recon009.md](08-deep-analysis-recon009.md) — targeted Ghidra analysis
  (MidiComm_bass loader, VSync, QPC, learning statistics)

## Confirmed Findings (with REA Evidence) — RECON 009 adds C13–C16

| # | Finding | Evidence |
|---|---|---|
| C13 | Central BASS loader: FUN_140333e70 = MidiComm_bass.cpp — LoadLibraryW(bass.dll→bassmidi.dll) + per-symbol GetProcAddress, BASS_MIDI_GetVersion queried, graceful degradation ("built-in synth unavailable"/"Disabling built-in synth"), version gating ("Unexpected BASS version. We want <X>"; rejects "BASSMIDI <=2.4.14") | ev_2938dcaf… + facets (strings/names/callers) |
| C14 | VSync: FUN_1401277f0 resolves wglGetExtensionsStringEXT, checks WGL_EXT_swap_control, and enables wglSwapIntervalEXT; thread-safe init guard | ev_fb03866d…, ev_9d964284… |
| C15 | QPC: wrapper FUN_140068c80 + 2 direct uses (FUN_14038f360, FUN_14039406c); clock shared with win10-midi.dll | xrefs EXTERNAL:0x93, ev_4e5888a6… |
| C16 | Per-profile learning statistics: statRhythm, statMelody, statTotalSongs, statFirstSong, statNotesHeld, statTotalNotes, statRecital, profileDetailsScreen (FUN_140325fe0, 2,889 B) | ev_86acae76… |

| # | Finding | Evidence |
|---|---|---|
| C1 | Synthesia.exe: PE32+ amd64, 20,153,848 B, base 0x140000000, 9 segments, .text 4,190,208 B, .rsrc 14,675,968 B; 11,109 procedures, 9,684 strings (Ghidra 12.2) | ev_57d087cb…, ev_ff9d16f8… |
| C2 | 16 system DLLs in static imports, 386 imports, 0 delay-imports | ev_57d087cb… |
| C3 | H1: BASS+BASSMIDI are the synthesis/audio engines, dynamically loaded (25 BASS_*/BASS_MIDI_* symbols as strings + `bassmidi` + LoadLibrary*/GetProcAddress) | ev_57d087cb… + string scan 008 |
| C4 | bassmidi.dll statically imports bass.dll ONLY for BASS_FXReset; primary integration via add-on contract (BASSplugin/BASS_PluginLoad) — hypothesized mechanism (H4) | ev_87c19c11… |
| C5 | win10-midi.dll = C++/WinRT wrapper for Windows 10 MIDI: 11 winrt_* exports (init/open in/out/send/reset/port_count/name/is_bluetooth/free) | ev_e208f85e…, ev_941667e6… |
| C6 | Three MIDI backends in Synthesia: WINMM (static), WinRT (wrapper), BASS (synthesis) — classes MidiComm*/MidiState/Track/Event/Channel/Markers | ev_57d087cb… + strings |
| C7 | Device discovery: SetupDi* (Synthesia.exe) + CM_* (win10-midi.dll) | ev_57d087cb…, ev_941667e6… |
| C8 | Graphics stack: OpenGL via WGL + GDI32 + GDI+ (text/2D); `wglSwap` resolved at runtime | ev_57d087cb… + strings |
| C9 | Timing: QPC/QPF, GetTickCount(64), timeBeginPeriod/endPeriod | ev_57d087cb… |
| C10 | Concurrency: threads, threadpool work, SRW locks, condvars, lock-free SList; PPL in the WinRT wrapper | ev_57d087cb…, ev_941667e6… |
| C11 | Version: Synthesia 10.9 (readme.html + synthesiagame.com) | public docs |
| C12 | Identity of the 8 files in _ref\Synthesia: RECON 002×004 hashes = 8/8 | Session Assistant validation |

## Partially Confirmed Hypotheses

- H1 → CONFIRMED (C3). H4 (BASSplugin/PluginLoad as add-on registration) → plausible, unobserved.
- H2 (WS2_32 ordinals 8/9/14/15) and H3 (WinHTTP = updater) → UNCONFIRMED (ev_57d087cb…).
- Lighted keyboard via midiOut (public docs) → consistent with `MidiCommOutWindows`, mechanism unobserved.

## Unverified Information

- Internal semantics of any function (decompilation not authorized in this phase).
- Which BASS functions beyond the 25 strings are used; actual configuration parameters.
- Contents of `.rsrc` resources (not extracted, by restriction).
- Network role (H2/H3); endpoints; commercial activation (EXCLUDED by restriction).
- Internal structure of Notebook, sheet music, accuracy evaluation.

## Global Limitations

- Static analysis + public documentation: no runtime behavior observed; Synthesia was never executed.
- Strings extracted via local read-only ASCII scan (no REA evidence ID; method logged in RECON 008).
- Ghidra counts cover defined items only (ev_87be2b4b…).
- BASS licensing recorded as fact (free for non-commercial use; paid commercial license) — no architecture decision for La Rust Piano has been made (out of scope).

## Open Items (Suggested Next RECONs)

1. Remaining targeted decompilation (authorization already covered by RECON 009; remaining budget):
   render/scene loop (FallingNotes → GL), Melody Practice played-vs-expected comparison,
   MidiCommOutBass → BASS_MIDI_StreamEvents bridge (per-event flow), musical clock derivation.
2. Resolution of H2 (WS2_32 ordinals) and H3 (WinHTTP) — if networking enters scope.
3. `.rsrc` resource inventory (types already in ev_46effdf0…) — only with explicit authorization.
4. Binary versions of bass.dll/bassmidi.dll (BASS_GetVersion would require execution — prohibited).
5. "Notebook"/modes in UTF-16 — Ghidra defined strings do not cover them (inventory gap).
