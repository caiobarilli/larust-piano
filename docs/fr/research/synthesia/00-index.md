> **Langue :** **Français** · [Português (BR)](../../../pt-BR/research/synthesia/00-index.md) · [English (US)](../../../en-US/research/synthesia/00-index.md) · [繁體中文](../../../zh-TW/research/synthesia/00-index.md)

# Dossier technique — Synthesia 10.9 (base de connaissances pour La Rust Piano)

RECON 001–009 | Mis à jour : RECON 009 | Cible : `_ref\Synthesia\` (statique, lecture seule)
Aucun code propriétaire, aucune ressource extraite ni aucun mécanisme d'activation n'est reproduit ici.

## Documents

- [01-midi.md](01-midi.md) — win10-midi.dll (WinRT), WINMM, 3 backends MIDI, découverte de périphériques
- [02-audio-engine.md](02-audio-engine.md) — BASS/BASSMIDI, H1 CONFIRMÉE, soundfonts, événements
- [03-graphics.md](03-graphics.md) — OpenGL/WGL + GDI+ + GDI32, .rsrc ~14 Mo, FallingNotes
- [04-timing.md](04-timing.md) — QPC/QPF, timeBeginPeriod, synchronisation d'événements
- [05-concurrency.md](05-concurrency.md) — threads/pools/verrous, mémoire, goulots d'étranglement publics
- [06-learning-experience.md](06-learning-experience.md) — modes de pratique (documentation publique)
- [07-architecture-map.md](07-architecture-map.md) — carte des sous-systèmes, flux, lacunes
- [08-deep-analysis-recon009.md](08-deep-analysis-recon009.md) — analyse Ghidra ciblée
  (chargeur MidiComm_bass, VSync, QPC, statistiques d'apprentissage)

## Découvertes confirmées (avec preuves REA) — RECON 009 ajoute C13–C16

| # | Découverte | Preuve |
|---|---|---|
| C13 | Chargeur BASS central : FUN_140333e70 = MidiComm_bass.cpp — LoadLibraryW(bass.dll→bassmidi.dll) + GetProcAddress par symbole, BASS_MIDI_GetVersion consulté, dégradation gracieuse (« built-in synth unavailable » / « Disabling built-in synth »), filtrage de version (« Unexpected BASS version. We want <X> » ; rejette « BASSMIDI <=2.4.14 ») | ev_2938dcaf… + facets (strings/names/callers) |
| C14 | VSync : FUN_1401277f0 résout wglGetExtensionsStringEXT, teste WGL_EXT_swap_control et active wglSwapIntervalEXT ; garde d'initialisation thread-safe | ev_fb03866d…, ev_9d964284… |
| C15 | QPC : wrapper FUN_140068c80 + 2 utilisations directes (FUN_14038f360, FUN_14039406c) ; horloge partagée avec win10-midi.dll | xrefs EXTERNAL:0x93, ev_4e5888a6… |
| C16 | Statistiques d'apprentissage par profil : statRhythm, statMelody, statTotalSongs, statFirstSong, statNotesHeld, statTotalNotes, statRecital, profileDetailsScreen (FUN_140325fe0, 2 889 o) | ev_86acae76… |

| # | Découverte | Preuve |
|---|---|---|
| C1 | Synthesia.exe : PE32+ amd64, 20 153 848 o, base 0x140000000, 9 segments, .text 4 190 208 o, .rsrc 14 675 968 o ; 11 109 procédures, 9 684 chaînes (Ghidra 12.2) | ev_57d087cb…, ev_ff9d16f8… |
| C2 | 16 DLL système dans les imports statiques, 386 imports, 0 delay-imports | ev_57d087cb… |
| C3 | H1 : BASS+BASSMIDI sont les moteurs de synthèse/audio, chargés dynamiquement (25 symboles BASS_*/BASS_MIDI_* sous forme de chaînes + `bassmidi` + LoadLibrary*/GetProcAddress) | ev_57d087cb… + scan de chaînes 008 |
| C4 | bassmidi.dll importe statiquement bass.dll UNIQUEMENT pour BASS_FXReset ; intégration principale via le contrat d'add-on (BASSplugin/BASS_PluginLoad) — mécanisme hypothétique (H4) | ev_87c19c11… |
| C5 | win10-midi.dll = wrapper C++/WinRT pour le MIDI de Windows 10 : 11 exports winrt_* (init/open in/out/send/reset/port_count/name/is_bluetooth/free) | ev_e208f85e…, ev_941667e6… |
| C6 | Trois backends MIDI dans Synthesia : WINMM (statique), WinRT (wrapper), BASS (synthèse) — classes MidiComm*/MidiState/Track/Event/Channel/Markers | ev_57d087cb… + chaînes |
| C7 | Découverte de périphériques : SetupDi* (Synthesia.exe) + CM_* (win10-midi.dll) | ev_57d087cb…, ev_941667e6… |
| C8 | Pile graphique : OpenGL via WGL + GDI32 + GDI+ (texte/2D) ; `wglSwap` résolu à l'exécution | ev_57d087cb… + chaînes |
| C9 | Gestion du temps : QPC/QPF, GetTickCount(64), timeBeginPeriod/endPeriod | ev_57d087cb… |
| C10 | Concurrence : threads, threadpool work, verrous SRW, variables de condition, SList sans verrou ; PPL dans le wrapper WinRT | ev_57d087cb…, ev_941667e6… |
| C11 | Version : Synthesia 10.9 (readme.html + synthesiagame.com) | documentation publique |
| C12 | Identité des 8 fichiers de _ref\Synthesia : empreintes RECON 002×004 = 8/8 | validation Session Assistant |

## Hypothèses partiellement confirmées

- H1 → CONFIRMÉE (C3). H4 (BASSplugin/PluginLoad comme enregistrement de l'add-on) → plausible, non observée.
- H2 (ordinaux WS2_32 8/9/14/15) et H3 (WinHTTP = mise à jour) → NON CONFIRMÉES (ev_57d087cb…).
- Clavier lumineux via midiOut (documentation publique) → cohérent avec `MidiCommOutWindows`, mécanisme non observé.

## Informations non vérifiées

- Sémantique interne des fonctions (décompilation non autorisée à cette phase).
- Fonctions BASS utilisées au-delà des 25 chaînes ; paramètres réels de configuration.
- Contenu des ressources de .rsrc (non extrait, par restriction).
- Rôle du réseau (H2/H3) ; points de terminaison ; activation commerciale (EXCLUE par restriction).
- Structure interne de Notebook, partition, évaluation de la précision.

## Limitations globales

- Analyse statique + documentation publique : aucun comportement à l'exécution observé ; Synthesia n'a jamais été exécuté.
- Chaînes extraites par scan ASCII local en lecture seule (sans evidence ID REA ; méthode consignée dans RECON 008).
- Les comptages Ghidra couvrent uniquement les éléments définis (ev_87be2b4b…).
- La licence BASS est consignée comme fait (gratuite pour un usage non commercial ; commerciale payante) — aucune décision d'architecture pour La Rust Piano n'a été prise (hors périmètre).

## Points en suspens (prochains RECON suggérés)

1. Décompilation ciblée restante (autorisation déjà couverte par RECON 009 ; budget restant) :
   boucle de rendu/scène (FallingNotes → GL), comparaison exécuté-attendu de Melody Practice,
   pont MidiCommOutBass → BASS_MIDI_StreamEvents (flux par événement), dérivation de l'horloge musicale.
2. Résolution de H2 (ordinaux WS2_32) et H3 (WinHTTP) — si le réseau entre dans le périmètre.
3. Inventaire des ressources de .rsrc (types déjà dans ev_46effdf0…) — uniquement sur autorisation explicite.
4. Versions binaires de bass.dll/bassmidi.dll (BASS_GetVersion exigerait une exécution — interdite).
5. « Notebook »/modes en UTF-16 — les chaînes définies par Ghidra ne les couvrent pas (lacune d'inventaire).
