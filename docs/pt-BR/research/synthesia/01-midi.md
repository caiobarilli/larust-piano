> **Idioma:** [Français](../../../fr/research/synthesia/01-midi.md) · **Português (BR)** · [English (US)](../../../en-US/research/synthesia/01-midi.md) · [繁體中文](../../../zh-TW/research/synthesia/01-midi.md)

# RECON 008 — Subsistema MIDI do Synthesia 10.9

Fonte: análise estática (REA 7.0.0) + strings ASCII locais (leitura read-only) + docs públicas.
Alvo: `_ref\Synthesia\win10-midi.dll` e `Synthesia.exe` (somente leitura; nada executado).

## win10-midi.dll — wrapper WinRT MIDI

- SHA-256 `971e15ee5d21460334accffa11f100be46cce3eee6416e68b014da3a7681ac37`, 145.400 B (RECON 004).
- PE32+ amd64. Compilado em C++/CX (imports de `vccorlib140.DLL`: `Platform::Object`, `Platform::Heap`,
  `__abi_WinRTraise*`).
- 11 exports, API interna do Synthesia (ev_e208f85eb4a8ca51eaffc5de916378622992499119c7fc52fc86c0321555afb5):
  `winrt_initialize_midi`, `winrt_open_midi_in_port`, `winrt_open_midi_out_port`,
  `winrt_midi_out_port_send`, `winrt_midi_out_reset`, `winrt_midi_port_count`, `winrt_midi_port_name`,
  `winrt_midi_port_is_bluetooth`, `winrt_free_midi`, `winrt_free_midi_in_port`, `winrt_free_midi_out_port`.
- Imports (ev_941667e66d8a7f88e13fec257cd97e34a39c1e207b279cef272a867c783be4be, coverage complete):
  - `RoInitialize`/`RoUninitialize` + API de strings WinRT (`WindowsCreateString` etc.) → uso da
    Windows Runtime MIDI API (namespace `Windows.Media.Midi` na plataforma; o namespace exato NÃO é
    observável estaticamente — ver limitações).
  - `CFGMGR32.dll`: `CM_Get_DevNode_PropertyW`, `CM_Get_Parent`, `CM_Locate_DevNodeW` — navegação na
    árvore de dispositivos (hipótese: classificação Bluetooth de portas, coerente com o export
    `winrt_midi_port_is_bluetooth`).
  - `ole32.dll`: `CoCreateFreeThreadedMarshaler`, `CoGetContextToken` — callbacks ágeis entre threads.
  - `MSVCP140.dll`: PPL/Concurrency (tarefas assíncronas), mutex/condvar.
  - KERNEL32: `CreateEventW`, `SetEvent`, `ResetEvent`, SRWLocks, `QueryPerformanceCounter`.
- Sem chamadas ao servidor MIDI do WinRT visíveis no import estático (ativamento via
  `RoGetActivationFactory`/`RoActivateInstance` resolvido em runtime — não observado).

## Synthesia.exe — três back-ends MIDI

Do import estático (ev_57d087cb47a85efa441274250a6be36b629d8442f0d2448dedc8a5c9f37ba7b2) e do scan
de strings (RECON 008):

1. **WINMM clássico** — 21 funções `midiIn*`/`midiOut*` importadas estaticamente
   (Open/Close/AddBuffer/Start/Stop/Reset/GetNumDevs/GetDevCapsW/Prepare/Unprepare,
   ShortMsg/LongMsg) + `timeBeginPeriod`/`timeEndPeriod`.
2. **WinRT (Windows 10 MIDI)** — wrapper `win10-midi.dll` acima (carga dinâmica).
3. **BASS** — eventos encaminhados ao stream MIDI do BASSMIDI para síntese
   (strings `MidiCommOutBass`, `BASS_MIDI_StreamEvents`, `BASS_MIDI_StreamEvent`).

Nomes de classes internas encontrados como strings: `MidiComm`, `MidiCommIn`, `MidiCommOut`,
`MidiCommInWindows`, `MidiCommOutWindows`, `MidiCommOutBass`, `MidiCommDescription`, `MidiState`,
`MidiTrack`, `MidiEvent`, `MidiChannel`, `MidiMarkers`.

## Descoberta de dispositivos

- `Synthesia.exe` importa `SETUPAPI.dll` (`SetupDiGetClassDevsA`, `SetupDiEnumDeviceInterfaces`,
  `SetupDiGetInterfaceDetailA`, `SetupDiEnumDeviceInfo`, `SetupDiGetDeviceRegistryPropertyA`,
  `SetupDiDestroyDeviceInfoList`) — enumeração de interfaces de dispositivo (padrão para MIDI/USB-MIDI).
- `win10-midi.dll` usa `CFGMGR32` (propriedades/pais de devnode) para as portas WinRT.

## Eventos de notas, intensidade e pedais

- **Capacidade das libs (docs oficiais un4seen + exports)**: BASSMIDI suporta eventos MIDI
  completos via `BASS_MIDI_StreamEvents`/`BASS_MIDI_StreamEvent` (nota-on/off, velocidade, CC —
  incluindo pedal, marcadores de letra via `BASS_MIDI_StreamGetMarks`).
- **Uso pelo Synthesia**: strings comprovam que `BASS_MIDI_StreamEvents` e `BASS_MIDI_StreamEvent`
  são resolvidos em runtime. O mapeamento exato nota→evento (CC 64/67 para pedais etc.) NÃO é
  observável sem descompilação — registrado como lacuna.

## Limitações

- Imports PE não provam binding/alcance em runtime (limitação declarada do evidence).
- Namespace WinRT exato usado pelo wrapper não confirmado.
- Semântica de uso das funções (quem chama quando) exige descompilação — fora do escopo desta fase.
