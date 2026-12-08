> **Language:** [Français](../../../fr/research/synthesia/01-midi.md) · [Português (BR)](../../../pt-BR/research/synthesia/01-midi.md) · **English (US)** · [繁體中文](../../../zh-TW/research/synthesia/01-midi.md)

# RECON 008 — Synthesia 10.9 MIDI Subsystem

Source: static analysis (REA 7.0.0) + local ASCII strings (read-only) + public documentation.
Target: `_ref\Synthesia\win10-midi.dll` and `Synthesia.exe` (read-only; nothing executed).

## win10-midi.dll — WinRT MIDI Wrapper

- SHA-256 `971e15ee5d21460334accffa11f100be46cce3eee6416e68b014da3a7681ac37`, 145,400 B (RECON 004).
- PE32+ amd64. Compiled in C++/CX (imports from `vccorlib140.DLL`: `Platform::Object`, `Platform::Heap`,
  `__abi_WinRTraise*`).
- 11 exports, internal Synthesia API (ev_e208f85eb4a8ca51eaffc5de916378622992499119c7fc52fc86c0321555afb5):
  `winrt_initialize_midi`, `winrt_open_midi_in_port`, `winrt_open_midi_out_port`,
  `winrt_midi_out_port_send`, `winrt_midi_out_reset`, `winrt_midi_port_count`, `winrt_midi_port_name`,
  `winrt_midi_port_is_bluetooth`, `winrt_free_midi`, `winrt_free_midi_in_port`, `winrt_free_midi_out_port`.
- Imports (ev_941667e66d8a7f88e13fec257cd97e34a39c1e207b279cef272a867c783be4be, complete coverage):
  - `RoInitialize`/`RoUninitialize` + WinRT string API (`WindowsCreateString`, etc.) → use of the
    Windows Runtime MIDI API (`Windows.Media.Midi` namespace on the platform; the exact namespace is NOT
    statically observable — see limitations).
  - `CFGMGR32.dll`: `CM_Get_DevNode_PropertyW`, `CM_Get_Parent`, `CM_Locate_DevNodeW` — device tree
    traversal (hypothesis: Bluetooth port classification, consistent with the
    `winrt_midi_port_is_bluetooth` export).
  - `ole32.dll`: `CoCreateFreeThreadedMarshaler`, `CoGetContextToken` — agile cross-thread callbacks.
  - `MSVCP140.dll`: PPL/Concurrency (asynchronous tasks), mutex/condvar.
  - KERNEL32: `CreateEventW`, `SetEvent`, `ResetEvent`, SRW locks, `QueryPerformanceCounter`.
- No calls to the WinRT MIDI server visible in static imports (activation via
  `RoGetActivationFactory`/`RoActivateInstance` resolved at runtime — unobserved).

## Synthesia.exe — Three MIDI Backends

From static imports (ev_57d087cb47a85efa441274250a6be36b629d8442f0d2448dedc8a5c9f37ba7b2) and the string
scan (RECON 008):

1. **Classic WINMM** — 21 statically imported `midiIn*`/`midiOut*` functions
   (Open/Close/AddBuffer/Start/Stop/Reset/GetNumDevs/GetDevCapsW/Prepare/Unprepare,
   ShortMsg/LongMsg) + `timeBeginPeriod`/`timeEndPeriod`.
2. **WinRT (Windows 10 MIDI)** — `win10-midi.dll` wrapper above (dynamically loaded).
3. **BASS** — events routed to the BASSMIDI stream for synthesis
   (strings `MidiCommOutBass`, `BASS_MIDI_StreamEvents`, `BASS_MIDI_StreamEvent`).

Internal class names found as strings: `MidiComm`, `MidiCommIn`, `MidiCommOut`,
`MidiCommInWindows`, `MidiCommOutWindows`, `MidiCommOutBass`, `MidiCommDescription`, `MidiState`,
`MidiTrack`, `MidiEvent`, `MidiChannel`, `MidiMarkers`.

## Device Discovery

- `Synthesia.exe` imports `SETUPAPI.dll` (`SetupDiGetClassDevsA`, `SetupDiEnumDeviceInterfaces`,
  `SetupDiGetInterfaceDetailA`, `SetupDiEnumDeviceInfo`, `SetupDiGetDeviceRegistryPropertyA`,
  `SetupDiDestroyDeviceInfoList`) — device interface enumeration (standard for MIDI/USB-MIDI).
- `win10-midi.dll` uses `CFGMGR32` (devnode properties/parents) for WinRT ports.

## Note, Velocity, and Pedal Events

- **Library capability (official un4seen docs + exports)**: BASSMIDI supports full MIDI events via
  `BASS_MIDI_StreamEvents`/`BASS_MIDI_StreamEvent` (note-on/off, velocity, CC — including pedals,
  lyric markers via `BASS_MIDI_StreamGetMarks`).
- **Usage by Synthesia**: strings prove `BASS_MIDI_StreamEvents` and `BASS_MIDI_StreamEvent` are
  resolved at runtime. The exact note→event mapping (CC 64/67 for pedals, etc.) is NOT observable
  without decompilation — logged as a gap.

## Limitations

- PE imports do not prove runtime binding or reachability (declared evidence limitation).
- Exact WinRT namespace used by the wrapper is unconfirmed.
- Function usage semantics (who calls what and when) require decompilation — out of scope for this phase.
