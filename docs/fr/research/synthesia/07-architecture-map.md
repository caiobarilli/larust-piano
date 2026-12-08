> **Langue :** **Français** · [Português (BR)](../../../pt-BR/research/synthesia/07-architecture-map.md) · [English (US)](../../../en-US/research/synthesia/07-architecture-map.md) · [繁體中文](../../../zh-TW/research/synthesia/07-architecture-map.md)

# RECON 008 — Carte architecturale de Synthesia 10.9 (étayée par preuves)

Analyse statique uniquement. Les flux listés reposent sur les preuves citées ; ce qui relève de l'inférence est signalé.

## Sous-systèmes et responsabilités

| Sous-système | Composants | Preuve |
|---|---|---|
| Fenêtre/entrée UI | USER32 (fenêtre, DPI, tactile, clavier, SendInput) | ev_57d087cb… |
| Rendu | OPENGL32/wgl* + GDI32 + gdiplus (2D/texte) | ev_57d087cb… ; chaîne `wglSwap` |
| MIDI-in (matériel) | WINMM midiIn* + wrapper WinRT `win10-midi.dll` | ev_57d087cb… ; ev_941667e6… ; ev_e208f85e… |
| Découverte de périphériques | SETUPAPI (SetupDi*) + CFGMGR32 (devnode) | ev_57d087cb… ; ev_941667e6… |
| Modèle musical interne | chaînes `MidiComm{In,Out}{,Windows,Bass}`, `MidiState/Track/Event/Channel/Markers` | scan de chaînes RECON 008 |
| Synthèse | BASSMIDI : StreamCreate/Events/Event, FontInit(User)/Load/Compact/SetVolume | chaînes RECON 008 ; ev_8cbb555d… |
| Sortie audio | BASS : Init/Free/Pause, ChannelPlay/SetSync/SetAttribute | chaînes RECON 008 ; ev_3946d7f1… |
| MIDI-out (matériel) | WINMM midiOut* (incl. ShortMsg/LongMsg) + `MidiCommOutWindows` | ev_57d087cb… ; chaînes |
| Réseau/boutique | WINHTTP (10 fonctions), WININET, WS2_32 (ordinaux 8/9/14/15) | ev_57d087cb… |
| Fiabilité | dbghelp `MiniDumpWriteDump` | ev_57d087cb… |
| Concurrence | threads, threadpool, SRW/condvars, PPL (win10-midi) | ev_57d087cb… ; ev_941667e6… |

## Flux de données étayés

1. **Découverte → ouverture** : SetupDi/CM_* → énumération des ports → `midiInGetNumDevs/Open` (WINMM)
   ou `winrt_midi_port_count`/`winrt_open_midi_in_port` (WinRT).
2. **Entrée → modèle** : événements de port (`midiInAddBuffer`/`ShortMsg` pour WINMM ; callbacks du
   wrapper WinRT) → `MidiCommIn` → `MidiState`/`MidiTrack`/`MidiEvent`.
3. **Lecture → synthèse** : modèle musical → `MidiCommOutBass` → `BASS_MIDI_StreamEvents`/
   `StreamEvent` → soundfont (FontInit/Load) → flux BASS → sortie (BASS_ChannelPlay).
4. **Lecture → matériel** : `MidiCommOutWindows` → `midiOutShortMsg`/`midiOutLongMsg`
   (ex. claviers lumineux — documentation publique).
5. **UI** : boucle de rendu GL (`wglSwap`) alimentée par le temps musical (QPC + position du canal
   — lien spécifique NON observé).
6. **Réseau** : WinHTTP/WS2_32 (rôle inconnu — probablement mise à jour/boutique ; NON VÉRIFIÉ).

## Dépendances entre composants

- `bassmidi.dll` → `bass.dll` (import statique d'une seule fonction : `BASS_FXReset` ; intégration
  principale par le contrat d'add-on `BASSplugin` — hypothèse déclarée).
- `win10-midi.dll` → WinRT (RoInitialize), CFGMGR32, ole32, PPL.
- `Synthesia.exe` → toutes les DLL locales par chargement dynamique (`LoadLibrary*` + `GetProcAddress`),
  à l'exception des DLL système dans la table d'imports.

## Lacunes de connaissance (ne pas combler par des suppositions)

1. Sémantique interne des fonctions/classes (exige une décompilation — non autorisée à cette phase).
2. Pipeline exact de rendu (GL vs GDI+ par couche ; shaders ; graphe de scène).
3. Dérivation de l'horloge musicale et couplage UI↔BASS.
4. Fonctions BASS utilisées par Synthesia au-delà des 25 chaînes (ex. BASS_Update, BASS_SetVolume).
5. Rôle du réseau (ordinaux WS2_32, points de terminaison WinHTTP) — consigné, NON examiné
   (hors périmètre déclaré et tangent à l'activation commerciale, exclu par restriction).
6. Emplacement/empaquetage des soundfonts dans le produit installé.
7. Structure interne de Notebook/statistiques de progression.
8. Tracé de la partition (MusicXML → visuel ; la 10.8 indique que les infos supplémentaires ne sont pas encore utilisées).

## Hypothèses ouvertes (non confirmées à cette phase)

- H2 (RECON 005) : ordinaux WS2_32 8/9/14/15 = WSAStartup/WSACleanup/gethostbyname/socket — non résolue.
- H3 (RECON 005) : WinHTTP/WinINET = mise à jour automatique — non confirmée.
- H4 : add-on BASSMIDI enregistré via `BASS_PluginLoad`/`BASSplugin` — mécanisme plausible, non observé.
  (RECON 009 : le chargeur MidiComm_bass — C13 — utilise GetProcAddress par symbole ; l'enregistrement du
  plugin lui-même n'est pas apparu dans l'analyse. H4 reste ouverte.)
