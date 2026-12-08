> **Langue :** **Français** · [Português (BR)](../../../pt-BR/research/synthesia/08-deep-analysis-recon009.md) · [English (US)](../../../en-US/research/synthesia/08-deep-analysis-recon009.md) · [繁體中文](../../../zh-TW/research/synthesia/08-deep-analysis-recon009.md)

# RECON 009 — Analyse approfondie (Ghidra 12.2, décompilation ciblée conceptuelle)

Session Ghidra éphémère sur `Synthesia.exe` (SHA-256 7fbfa73d…361f). Restriction de la passe :
compréhension CONCEPTUELLE des mécanismes — aucun code décompilé n'est reproduit dans ce document
et aucun algorithme ne sera transcrit ; uniquement des descriptions comportementales et des faits nommés.

## Moteur musical — FUN_140333e70 (MidiComm_bass.cpp)

Procédure de 5 074 o (0x140333e70–0x140335241), 1 070 instructions, 36 blocs, 31 chaînes
référencées (dossier ev_2938dcaf… ; facettes ev citées ci-dessous). Découvertes :

- **Identité** : références au chemin de compilation `C:\TeamCityAgent\work\…\src\Synthesia\midi\MidiComm_bass.cpp`
  — le module BASS de Synthesia se nomme `MidiComm_bass` (cohérent avec les classes MidiComm*).
- **Séquence de chargement** (attestée par les références de chaînes aux adresses du corps) :
  `LoadLibraryW("bass.dll")` → `GetProcAddress` par symbole → `LoadLibraryW("bassmidi.dll")` →
  idem → `BASS_MIDI_GetVersion` consulté plusieurs fois.
- **Dégradation gracieuse** : chaînes « Unable to load bass.dll, built-in synth will be unavailable. »,
  « Unable to load bassmidi.dll, built-in synth will be unavailable. », « Unable to find '<X>' in
  bass[.dll|midi.dll], built-in synth will be unavailable. », « .  Disabling built-in synth. »
  → le synthé BASSMIDI correspond au « built-in synth » et l'application fonctionne sans lui si le chargement échoue.
- **Filtrage de version** : « Unexpected BASS version.  We want <X> » (BASS), « BASSMIDI <=2.4.14 »
  (rejette BASSMIDI ≤ 2.4.14 — exige > 2.4.14 ; le texte cible exact se trouve dans le binaire, cité comme
  preuve et non comme spécification propre). « Found <version> » en cas de succès.
- **Fonctions appelées externes** : LoadLibraryW, GetProcAddress, FreeLibrary (KERNEL32) + ~26 fonctions internes.
  Appelants : 0x14011d7a0, 0x1402d4880, 0x140336070 (chemin d'initialisation de l'application — non
  analysé en profondeur lors de cette passe).
- H4 (enregistrement via BASSplugin/PluginLoad) : demeure un mécanisme probable ; le chargeur de
  MidiComm_bass utilise GetProcAddress explicite par symbole (modèle d'hôte BASS à chargement flexible).
  Aucune confirmation de l'enregistrement de plugin observée lors de cette passe.

## Pipeline graphique — VSync : FUN_1401277f0 (ev_fb03866d…, dossier ev_9d964284…)

- 38 instructions, 8 blocs. Résolveur de `wglGetProcAddress` (OPENGL32) pour
  `wglGetExtensionsStringEXT` → teste l'extension `WGL_EXT_swap_control` → si présente, récupère
  `wglSwapIntervalEXT` et stocke les pointeurs dans des données globales (DAT_140519d50/58).
- Initialisation protégée par une garde thread-safe C++ (`_Init_thread_header/_footer`).
- 3 appelants. Signification : le VSync du contexte WGL est configuré dynamiquement et uniquement lorsque
  l'extension existe ; l'intervalle effectif appliqué à l'exécution n'est PAS observable statiquement.

## Moteur temporel — utilisation de QueryPerformanceCounter (xrefs ev via `xrefs`)

- L'import IAT de QPC (EXTERNAL:0x93) compte 5 références : 3 sites de code
  (0x140068cb3, 0x14038f369, 0x1403940c2), 1 étiquette de chaîne (0x1403c90b9), 1 IAT.
- FUN_140068c80 (196 o) : wrapper QPC/QPF (0 appelant direct, 9 références entrantes —
  utilisation indirecte/virtuelle probable). FUN_14039406c (172 o) et FUN_14038f360 (25 o) : utilisations directes.
- win10-midi.dll importe également QPC (RECON 008) — l'horloge haute résolution est partagée
  entre l'audio et le MIDI.
- Toujours NON observé : où le temps musical est dérivé (position du canal BASS vs QPC pur).

## Moteur d'apprentissage — écran de statistiques : FUN_140325fe0 (ev_86acae76…)

- 2 889 o, 629 instructions, 39 blocs, 27 chaînes référencées. Chaînes d'interface/état :
  `statRhythm`, `statMelody`, `statTotalSongs`, `statFirstSong`, `statNotesHeld`,
  `statTotalNotes`, `statRecital`, `profileDetailsScreen`, `anonymousUser`, `calculating`,
  `table`, `titleText`, `footer`, `backButton`, `deleteButton`.
- **Interprétation (preuve de nomenclature, non d'algorithme)** : Synthesia conserve des
  statistiques par profil avec des catégories — rythme (rhythm), mélodie (melody), nombre total de morceaux,
  premier morceau (date), notes tenues (sustain/held), nombre total de notes, récital.
- « Notebook » n'apparaît pas dans les chaînes définies par Ghidra (UTF-16 ou empaqueté — lacune ; le scan ASCII
  local de RECON 008 a trouvé `Notebook`, potentiellement en UTF-8/bloc différent).
- Critères d'évaluation et erreurs : NON vérifiés lors de cette passe (fonction de comparaison
  exécuté-attendu non localisée ; exigerait une recherche supplémentaire au-delà du budget).

## Concurrence — observations ciblées

- Gardes d'initialisation thread-safe présentes même dans de petits modules (VSync) — modèle cohérent
  d'initialisation statique protégée (C++ `_Init_thread_*`).
- Le chargeur BASS centralise le chargement et le déchargement (FreeLibrary dans un appelé) — arrêt propre.
- Aucune donnée nouvelle sur les threads au-delà de RECON 008 lors de cette passe.

## Budget et transparence

- Appels MCP : ~74 (limite de 60 DÉPASSÉE — le coût provient de l'exploration des schémas de vues/facettes
  et des chaînes analyze_function + get_evidence_bundle). Durée : ~50 min sur 60.
- Session Ghidra ouverte une seule fois et fermée avec close_binary (nettoyage OK).
- Décompilation utilisée uniquement pour une lecture conceptuelle ; rien n'a été copié ni reproduit.
