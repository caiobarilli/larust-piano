> **Language:** [Français](../../../fr/research/synthesia/07-architecture-map.md) · [Português (BR)](../../../pt-BR/research/synthesia/07-architecture-map.md) · **English (US)** · [繁體中文](../../../zh-TW/research/synthesia/07-architecture-map.md)

# RECON 008 — Synthesia 10.9 Architecture Map (Evidence-Backed)

Static analysis only. Listed flows rely on cited evidence; inferences are explicitly marked.

## Subsystems and Responsibilities

| Subsystem | Components | Evidence |
|---|---|---|
| Window/UI input | USER32 (window, DPI, touch, keyboard, SendInput) | ev_57d087cb… |
| Rendering | OPENGL32/wgl* + GDI32 + gdiplus (2D/text) | ev_57d087cb…; string `wglSwap` |
| MIDI-in (hardware) | WINMM midiIn* + WinRT wrapper `win10-midi.dll` | ev_57d087cb…; ev_941667e6…; ev_e208f85e… |
| Device discovery | SETUPAPI (SetupDi*) + CFGMGR32 (devnode) | ev_57d087cb…; ev_941667e6… |
| Internal musical model | strings `MidiComm{In,Out}{,Windows,Bass}`, `MidiState/Track/Event/Channel/Markers` | string scan RECON 008 |
| Synthesis | BASSMIDI: StreamCreate/Events/Event, FontInit(User)/Load/Compact/SetVolume | strings RECON 008; ev_8cbb555d… |
| Audio output | BASS: Init/Free/Pause, ChannelPlay/SetSync/SetAttribute | strings RECON 008; ev_3946d7f1… |
| MIDI-out (hardware) | WINMM midiOut* (incl. ShortMsg/LongMsg) + `MidiCommOutWindows` | ev_57d087cb…; strings |
| Network/store | WINHTTP (10 functions), WININET, WS2_32 (ordinals 8/9/14/15) | ev_57d087cb… |
| Reliability | dbghelp `MiniDumpWriteDump` | ev_57d087cb… |
| Concurrency | threads, threadpool, SRW/condvars, PPL (win10-midi) | ev_57d087cb…; ev_941667e6… |

## Evidence-Backed Data Flows

1. **Discovery → open**: SetupDi/CM_* → enumerate ports → `midiInGetNumDevs/Open` (WINMM)
   or `winrt_midi_port_count`/`winrt_open_midi_in_port` (WinRT).
2. **Input → model**: port events (`midiInAddBuffer`/`ShortMsg` for WINMM; callbacks from the
   WinRT wrapper) → `MidiCommIn` → `MidiState`/`MidiTrack`/`MidiEvent`.
3. **Playback → synthesis**: musical model → `MidiCommOutBass` → `BASS_MIDI_StreamEvents`/
   `StreamEvent` → soundfont (FontInit/Load) → BASS stream → output (BASS_ChannelPlay).
4. **Playback → hardware**: `MidiCommOutWindows` → `midiOutShortMsg`/`midiOutLongMsg`
   (e.g., lighted keyboards — public docs).
5. **UI**: GL render loop (`wglSwap`) fed by musical time (QPC + channel position
   — specific link UNOBSERVED).
6. **Network**: WinHTTP/WS2_32 (unknown role — likely update/store; UNVERIFIED).

## Component Dependencies

- `bassmidi.dll` → `bass.dll` (static import of 1 function: `BASS_FXReset`; primary integration
  via the `BASSplugin` add-on contract — stated hypothesis).
- `win10-midi.dll` → WinRT (RoInitialize), CFGMGR32, ole32, PPL.
- `Synthesia.exe` → all local DLLs via dynamic loading (`LoadLibrary*` + `GetProcAddress`),
  except system DLLs in the import table.

## Knowledge Gaps (Do Not Fill with Assumptions)

1. Internal semantics of functions/classes (requires decompilation — not authorized in this phase).
2. Exact rendering pipeline (GL vs. GDI+ per layer; shaders; scene graph).
3. Musical clock derivation and UI↔BASS coupling.
4. Which BASS functions beyond the 25 strings Synthesia uses (e.g., BASS_Update, BASS_SetVolume).
5. Network role (WS2_32 ordinals, WinHTTP endpoints) — recorded, NOT investigated
   (out of declared scope and adjacent to commercial activation, excluded by restriction).
6. Location/packaging of soundfonts in the installed product.
7. Internal structure of Notebook/progress statistics.
8. Sheet music rendering (MusicXML → visual; 10.8 states extra info is not yet used).

## Open Hypotheses (Unconfirmed in This Phase)

- H2 (RECON 005): WS2_32 ordinals 8/9/14/15 = WSAStartup/WSACleanup/gethostbyname/socket — unresolved.
- H3 (RECON 005): WinHTTP/WinINET = automatic updater — unconfirmed.
- H4: BASSMIDI add-on registered via `BASS_PluginLoad`/`BASSplugin` — plausible mechanism, unobserved.
  (RECON 009: the MidiComm_bass loader — C13 — uses per-symbol GetProcAddress; plugin registration
  itself did not appear in the analysis. H4 remains open.)
