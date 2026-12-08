> **Language:** [Français](../../../fr/planning/grill-001/01-midi.md) · [Português (BR)](../../../pt-BR/planning/grill-001/01-midi.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-001/01-midi.md)

# GRILL 001 — MIDI Engineer (proposals)

Status: proposal (not a decision). Evidence: docs/research/synthesia/01-midi.md, 07-architecture-map.md, 08-deep-analysis-recon009.md; real MIDI validation (Win11 24H2).

## Real MIDI Validation (confirmed by coordinator)
- AKAI MPK Mini Mk II: USB `VID_09E8&PID_0045` interface MI_01, Status OK, Microsoft USB MIDI class-compliant driver (versions 10.0.26100.x).
- Windows MIDI Services (MIDI 2.0/WinRT) active: `MidiEndpoint` "MPK Mini Mk II" (`SWD\MIDISRV\MIDIU_KSA_…`) + 2 MMDEVAPI endpoints.
- WinMM: 1 IN port ("MPK Mini Mk II"), 2 OUT ports ("Microsoft GS Wavetable Synth", "MPK Mini Mk II").
- Event reception capability: input port exists; live key-press test depends on the Maintainer.

## Proposals
1. **Custom abstraction layer (Rust trait)** `MidiBackend`: `enumerate()`, `open_in(id)`, `open_out(id)`, `poll()`/callback, `send()`, `close()`; stable IDs (VID/PID+interface) to persist selection; a single `MidiEvent` type in the contract — backends only translate.
2. **Multiple backends by characteristic, runtime fallback** (mirrors Synthesia's 3 backends — doc 01):
   - WINMM (`midiIn*/midiOut*`): low callback latency, stable API, `timeBeginPeriod` sync; legacy C API, reentrant callbacks.
   - WinRT (`MidiEndpoint`): rich discovery, future MIDI 2.0; MIDI Services already active on host.
   - Cross-platform (candidate: `midir`-style bindings or custom wrapper): required if macOS/Linux enters scope.
   - Internal synthesis: MIDI-in events also feed the audio engine (equivalent to `MidiCommOutBass`).
   - Selection criteria: measured latency, unsafe surface, maintenance, hot-plug, license, real MIDI 2.0.
3. **Minimal event model**: `MidiEvent { tick_µs: u64, channel: u8, kind }`, `kind ∈ {NoteOn{note,velocity}, NoteOff{note}, Control{cc,value}, ProgramChange{program}}`. Chords = simultaneous NoteOns (no "chord" type); pedals = raw CC 64/66/67 + helpers.

## Justifications + Evidence
- Synthesia uses the same design: 3 backends behind `MidiComm/In/Out/OutWindows/OutBass` (doc 01/07).
- Synthesia's WinRT wrapper has narrow exports (`winrt_open_midi_in_port`, `port_count`, `port_is_bluetooth`) — a small port contract suffices; discovery (SETUPAPI/CFGMGR32) is separate from the port (doc 07 flow 1).
- CC enters BASSMIDI's event path (doc 02) — pedals travel through the same event channel.
- Shared QPC clock between host and wrapper (doc 08, C15) — timestamps live on the event, not in the backend.

## Risks
- WINMM callback vs WinRT latency (distinct threads): measure before choosing (hypothesis: <10 ms difference is irrelevant).
- Hot-plug: no evidence on how Synthesia handles it; proposal is to re-enumerate on error.
- Rust MIDI libraries: maintenance and unsafe usage vary; a custom WINMM binding is small (~10 functions).

## Foreseeable Divergences
- v1 with 1 backend (WINMM) vs Synthesia's set of 3 (each backend costs testing effort).
- Is MIDI 2.0 (UMP) essential? No evidence in Synthesia; the MPK is 1.0.

## Questions for the Maintainer
1. Are macOS/Linux in scope for v1?
2. Should backend failure be silent or visible in the UI?
3. Are lighted keyboards (MIDI-out) in scope for v1?
