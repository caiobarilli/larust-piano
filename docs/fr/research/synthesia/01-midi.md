> **Langue :** **Français** · [Português (BR)](../../../pt-BR/research/synthesia/01-midi.md) · [English (US)](../../../en-US/research/synthesia/01-midi.md) · [繁體中文](../../../zh-TW/research/synthesia/01-midi.md)

# RECON 008 — Sous-système MIDI de Synthesia 10.9

Source : analyse statique (REA 7.0.0) + chaînes ASCII locales (lecture seule) + documentation publique.
Cible : `_ref\Synthesia\win10-midi.dll` et `Synthesia.exe` (lecture seule ; rien n'a été exécuté).

## win10-midi.dll — wrapper WinRT MIDI

- SHA-256 `971e15ee5d21460334accffa11f100be46cce3eee6416e68b014da3a7681ac37`, 145 400 o (RECON 004).
- PE32+ amd64. Compilé en C++/CX (imports depuis `vccorlib140.DLL` : `Platform::Object`, `Platform::Heap`,
  `__abi_WinRTraise*`).
- 11 exports, API interne de Synthesia (ev_e208f85eb4a8ca51eaffc5de916378622992499119c7fc52fc86c0321555afb5) :
  `winrt_initialize_midi`, `winrt_open_midi_in_port`, `winrt_open_midi_out_port`,
  `winrt_midi_out_port_send`, `winrt_midi_out_reset`, `winrt_midi_port_count`, `winrt_midi_port_name`,
  `winrt_midi_port_is_bluetooth`, `winrt_free_midi`, `winrt_free_midi_in_port`, `winrt_free_midi_out_port`.
- Imports (ev_941667e66d8a7f88e13fec257cd97e34a39c1e207b279cef272a867c783be4be, couverture complète) :
  - `RoInitialize`/`RoUninitialize` + API de chaînes WinRT (`WindowsCreateString`, etc.) → utilisation de
    l'API Windows Runtime MIDI (espace de noms `Windows.Media.Midi` sur la plateforme ; l'espace de noms
    exact n'est PAS observable statiquement — voir limitations).
  - `CFGMGR32.dll` : `CM_Get_DevNode_PropertyW`, `CM_Get_Parent`, `CM_Locate_DevNodeW` — parcours de
    l'arborescence de périphériques (hypothèse : classification Bluetooth des ports, cohérente avec l'export
    `winrt_midi_port_is_bluetooth`).
  - `ole32.dll` : `CoCreateFreeThreadedMarshaler`, `CoGetContextToken` — callbacks agiles entre threads.
  - `MSVCP140.dll` : PPL/Concurrency (tâches asynchrones), mutex/condvar.
  - KERNEL32 : `CreateEventW`, `SetEvent`, `ResetEvent`, verrous SRW, `QueryPerformanceCounter`.
- Aucun appel au serveur MIDI de WinRT visible dans les imports statiques (activation via
  `RoGetActivationFactory`/`RoActivateInstance` résolue à l'exécution — non observée).

## Synthesia.exe — trois backends MIDI

D'après les imports statiques (ev_57d087cb47a85efa441274250a6be36b629d8442f0d2448dedc8a5c9f37ba7b2) et le scan
de chaînes (RECON 008) :

1. **WINMM classique** — 21 fonctions `midiIn*`/`midiOut*` importées statiquement
   (Open/Close/AddBuffer/Start/Stop/Reset/GetNumDevs/GetDevCapsW/Prepare/Unprepare,
   ShortMsg/LongMsg) + `timeBeginPeriod`/`timeEndPeriod`.
2. **WinRT (Windows 10 MIDI)** — wrapper `win10-midi.dll` ci-dessus (chargement dynamique).
3. **BASS** — événements acheminés vers le flux MIDI de BASSMIDI pour la synthèse
   (chaînes `MidiCommOutBass`, `BASS_MIDI_StreamEvents`, `BASS_MIDI_StreamEvent`).

Noms de classes internes trouvés sous forme de chaînes : `MidiComm`, `MidiCommIn`, `MidiCommOut`,
`MidiCommInWindows`, `MidiCommOutWindows`, `MidiCommOutBass`, `MidiCommDescription`, `MidiState`,
`MidiTrack`, `MidiEvent`, `MidiChannel`, `MidiMarkers`.

## Découverte de périphériques

- `Synthesia.exe` importe `SETUPAPI.dll` (`SetupDiGetClassDevsA`, `SetupDiEnumDeviceInterfaces`,
  `SetupDiGetInterfaceDetailA`, `SetupDiEnumDeviceInfo`, `SetupDiGetDeviceRegistryPropertyA`,
  `SetupDiDestroyDeviceInfoList`) — énumération d'interfaces de périphériques (standard pour MIDI/USB-MIDI).
- `win10-midi.dll` utilise `CFGMGR32` (propriétés/parents de devnode) pour les ports WinRT.

## Événements de notes, vélocité et pédales

- **Capacité des bibliothèques (documentation officielle un4seen + exports)** : BASSMIDI prend en charge
  des événements MIDI complets via `BASS_MIDI_StreamEvents`/`BASS_MIDI_StreamEvent` (note-on/off, vélocité,
  CC — y compris pédales, marqueurs de paroles via `BASS_MIDI_StreamGetMarks`).
- **Utilisation par Synthesia** : les chaînes prouvent que `BASS_MIDI_StreamEvents` et `BASS_MIDI_StreamEvent`
  sont résolus à l'exécution. La correspondance exacte note→événement (CC 64/67 pour les pédales, etc.) n'est
  PAS observable sans décompilation — consignée comme lacune.

## Limitations

- Les imports PE ne prouvent pas la liaison ni l'atteignabilité à l'exécution (limitation déclarée de la preuve).
- L'espace de noms WinRT exact utilisé par le wrapper n'est pas confirmé.
- La sémantique d'utilisation des fonctions (qui appelle quoi et quand) exige une décompilation — hors périmètre de cette phase.
