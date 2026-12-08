> **Langue :** **Français** · [Português (BR)](../../../pt-BR/research/synthesia/02-audio-engine.md) · [English (US)](../../../en-US/research/synthesia/02-audio-engine.md) · [繁體中文](../../../zh-TW/research/synthesia/02-audio-engine.md)

# RECON 008 — Moteur musical de Synthesia 10.9 (BASS / BASSMIDI)

Sources : un4seen.com (documentation officielle), REA target-free (imports/exports), chaînes ASCII locales,
documentation publique de Synthesia (readme.html, version 10.9).

## Responsabilités

- `bass.dll` — **BASS** (un4seen, famille 2.4 ; le site indique BASS 2.4.18.3) : sortie audio, mixage,
  flux (push/pull), samples, décodage (WAV/AIFF/MP3/OGG + ACM), tampons configurables,
  DSP/FX flottant 32 bits, enregistrement, 3D/EAX, système d'add-ons.
- `bassmidi.dll` — **BASSMIDI** (add-on officiel ; le site indique 2.4.16) : lecture MIDI et séquences
  d'événements personnalisées, synthèse par soundfonts SF2/SFZ (y compris SF2PACK et SF3 compressés),
  MIDI IN.

## Preuves REA

- `bass.dll` : 160 288 o, SHA-256 `94ff6f6d935292b6664779b06ddd6a63db274c962dc15e18723f9a46c5529d4f`
  (= RECON 004). Imports minimaux (ev_747da973ea61d2939d444ee8e4f37c47b45f05d078b61cdbd8b95a8f8e1d0020) :
  user32 (MessageBoxA/wsprintfA), kernel32 (VirtualAlloc/VirtualProtect/VirtualFree, GetProcAddress),
  MSACM32 (`acmStreamOpen`), WINMM (`mixerOpen`), ole32 (`CoInitialize`), SHLWAPI, msvcrt.
  Exports : 106 (ev_3946d7f18ef984e21d9eb9763806528d790a5390d6bc76eed62c6265e9008f5d) — API BASS_* complète.
- `bassmidi.dll` : 80 064 o, SHA-256 `68d8ad5a5d2c84ada144424710a63241b35e3fe58191694ef9bf37e248e0fa98`
  (= RECON 004). Imports (ev_87c19c11820145947c5b726f07e695fe915850505f6d262869b820f2378f1a65) : 5 DLL,
  11 fonctions — **seul `BASS_FXReset` est importé statiquement depuis bass.dll** (correction apportée au
  RECON 007, qui évoquait un « lien statique » large). Exports : 41
  (ev_8cbb555df233247c3e7daf9d25c363d5e697a82354f212e6867916b5aaa4486c), dont `BASSplugin` — point d'entrée
  du contrat d'add-on de BASS (le chargement par l'hôte passe par `BASS_PluginLoad`, exportée par bass.dll ;
  cet usage n'est PAS observable statiquement à cette phase).

## Hypothèse H1 (RECON 005) — CONFIRMÉE ; mécanisme de chargement détaillé dans RECON 009

`Synthesia.exe` contient, sous forme de chaînes ASCII (scan local en lecture seule, RECON 008), exactement 25
symboles BASS/BASSMIDI résolus à l'exécution via `GetProcAddress` (imports KERNEL32 confirmés dans
ev_57d087cb…), ainsi que le littéral `bassmidi` (cible du chargement dynamique). RECON 009 a confirmé le
chargeur : FUN_140333e70 = `MidiComm_bass.cpp` — LoadLibraryW(bass.dll) → GetProcAddress →
LoadLibraryW(bassmidi.dll) → GetProcAddress → vérification de version (BASS attendu ; BASSMIDI > 2.4.14)
→ dégradation gracieuse (« built-in synth unavailable » / « Disabling built-in synth ») —
voir docs/08-deep-analysis-recon009.md.

- Noyau : `BASS_Init`, `BASS_Free`, `BASS_Start`, `BASS_Pause`, `BASS_GetConfig`, `BASS_SetConfig`,
  `BASS_GetInfo`, `BASS_GetVersion`, `BASS_ErrorGetCode`, `BASS_StreamFree`, `BASS_PluginFree`,
  `BASS_ChannelPlay`, `BASS_ChannelSetSync`, `BASS_ChannelSetAttribute`.
- MIDI/synthèse : `BASS_MIDI_GetVersion`, `BASS_MIDI_StreamCreate`, `BASS_MIDI_StreamEvents`,
  `BASS_MIDI_StreamEvent`, `BASS_MIDI_StreamSetFonts`, `BASS_MIDI_FontInit`, `BASS_MIDI_FontInitUser`,
  `BASS_MIDI_FontLoad`, `BASS_MIDI_FontFree`, `BASS_MIDI_FontSetVolume`, `BASS_MIDI_FontCompact`.

## Lecture musicale, soundfonts, événements, tampons

- Synthèse : flux MIDI créé via `BASS_MIDI_StreamCreate` (pas nécessairement un fichier MIDI) et événements
  injectés avec `BASS_MIDI_StreamEvents`/`BASS_MIDI_StreamEvent` — synthèse orientée événements, non fichier.
- Soundfonts : chaînes `SoundFont`, `.sf2`, `.sf3` dans Synthesia.exe ; readme.html mentionne SoundFont
  (4 occurrences). `BASS_MIDI_FontInitUser` présent = prise en charge de sources de données personnalisées.
  L'emplacement physique des soundfonts embarqués n'a PAS été examiné (ressources non extraites).
- Tampons/synchronisation : capacité de BASS (BASS_Update/BASS_ChannelUpdate/BASS_ChannelSetSync,
  attributs glissants) confirmée dans les exports de bass.dll ; les fonctions utilisées par Synthesia au-delà
  des 25 symboles ci-dessus restent INCONNUES à cette phase.

## Limitations

- Version binaire exacte de BASS/BASSMIDI non confirmable sans exécuter `BASS_GetVersion` (interdit).
- Mécanisme BASSplugin/PluginLoad comme voie réelle d'enregistrement de l'add-on : hypothèse (non observée).
- Sémantique des paramètres de `BASS_MIDI_StreamSetFonts`/`BASS_ChannelSetAttribute` dans Synthesia :
  non observée (exige une décompilation).
