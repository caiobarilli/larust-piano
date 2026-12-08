> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-003/00-dossier.md) · [English (US)](../../../en-US/planning/grill-003/00-dossier.md) · [繁體中文](../../../zh-TW/planning/grill-003/00-dossier.md)

# GRILL 003 — Dossier consolidé (Expérience musicale et architecture fonctionnelle)

- **Date :** 2026-12-07
- **Coordinateur :** Étienne — L'Artisan du Code
- **Méthodologie :** 4 tours séquentiels × 4 sous-agents complémentaires (16 participations au total : Fonctionnel/UX, Rétro-ingénierie statique REA 7.0.0 + Ghidra 12.2, Architecture/Implémentation indépendante, Audit critique Devil's Advocate).
- **Gouvernance :** Zéro code propriétaire copié, zéro ressource extraite, zéro analyse de licence/protection, identité visuelle maintenue **strictement ouverte** (`DEC-11`).
- **Statut :** Les décisions `DEC-01` à `DEC-11` sont formellement approuvées par le Maintainer et enregistrées dans [ADR 0006](../../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md) et [ADR 0007](../../../../.ai/adr/0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md).

---

## 1. Couverture des 10 captures de référence `[OBS]`

| Capture | Écran observé | Contrôles et faits clés | Tour(s) |
|---|---|---|---|
| `IMG (1)` | Sélection de pratique du morceau | `Watch & Listen`, `Hands, colors & instruments`; grille 3×3 (`Melody`, `Rhythm`, `Recital` × `0/10` MG, `0/10` MD, `0/15` Deux mains = 105 pts); 4 onglets (`Instructions`, `Progress Summary`, `Line Graph`, `Scores`). Défaut PT-BR : retour ligne serré et faible contraste sur `0/10`. | R3, R4 |
| `IMG (2)` | Paramètres → `Avancé` + navigation latérale (8 sections) | 7 switches généraux (`Reduce Motion`, `Particles`, `Fanfare`, `Benchmark` [traduit `"Referência"`], `Touchscreen`, `What's New`, `Recently Played`) + 6 switches `Données MIDI` (`Program Change`, `Bank Select`, `SysEx`, `Pedal`, `Zero Volume Key Lights`, `Force Unique Track Channels`) + `Reset`. Section commerciale exclue de La Rust Piano. | R1, R4 |
| `IMG (3)` | Paramètres → `Gameplay` | 7 switches HUD (`Menu Bar`, `Title`, `Score`, `Praise`, `Paused Prompt`, `Progress Loss`, `Auto-Hide Cursor`); exécution (`Play All Input`, `Note Volume`, `Background`, `Auto-Octave`, `Labels`, `High Contrast Labels`, `Silence on Pause`); `Melody Practice` (`Continue when all held`, `Wrong notes stop song`, `Next-note helper dots`). | R3, R4 |
| `IMG (4)` | Paramètres → `Morceaux` | Dossier de création `(None)`; dossiers surveillés (`Desktop`, `Documents`, `Music`); `184` morceaux intégrés; actions `Help` et `+`. | R3, R4 |
| `IMG (5)` | Paramètres → `Périphériques musicaux` | Entrée : `Virtual Piano` (`18` touches), `MPK Mini Mk II` (`25` touches). Sortie : `Built-in MIDI Synthesizer` (`All`), `MPK Mini Mk II` (`Off`), `Microsoft GS Wavetable Synth` (`All` — risque de doublement/flanging `[INFERIDO]`). | R1, R4 |
| `IMG (6)` | `Free Play` — Sélecteur GM + barre supérieure + clavier | Barre (`Record`, `- 120 BPM +`, `Metronome`, `Gear`, `Zoom`, `La`, `Fullscreen`); 16 familles GM × 8 = 128 programmes; clavier affichant 29 touches visibles (`C3–E5`), repères verticaux B/C et E/F. | R1, R2 |
| `IMG (7)` | `Free Play` → Engrenage | `Color & Instrument`, `Recorded Tracks`, `Chord Name` (+ chiffre romain diatonique), `Key Signature` (cycle des quintes) + `Major` → `C Major`. | R2, R4 |
| `IMG (8)` | `Free Play` → Métronome | Volume (`100%`) + `Disabled` et 7 motifs rythmiques (`4/4 Rock 1/2/Off-beat/Bossanova`, `3/4 Rock Waltz 1/2`, `4/4 Clap`). | R1 |
| `IMG (9)` | `Free Play` → Loupe (Zoom/Plage) | Pan par glisser, 5 préréglages (`18`, `25`, `All 88`, `My Keyboard`, `Custom`; pas de préréglage `61`), `-`/`+` et `◀`/`▶`. | R2 |
| `IMG (10)` | `Free Play` → `La` (Étiquettes) | 2 onglets (`Key Labels` / `Note Labels`), 8 modes (aucun, octaves, mapping virtuel `A/W/S`, anglais `C/C#/D`, solfège fixe, solfège mobile, degrés `1/2/3`, noms simples `C/D/E`), filtre « uniquement mes notes » (débordement texte PT-BR observé), `Label Size` (`+0`). | R2, R4 |

---

## 2. Synthèse des preuves statiques REA + Ghidra 12.2 et confrontation aux RECONs 001–009 `[OBS]`

- **Correction de RECON 009 `C13` (`FUN_140333e70`) :** Le chargeur BASS ne rejette pas `BASSMIDI <= 2.4.14` ; `BASS_MIDI_GetVersion` est optionnel et la chaîne sert uniquement de journalisation lorsque le symbole est absent. Les 25 pointeurs BASS (`0x1405188a0..0x140518960`) sont confirmés ; les messages courts passent par `BASS_MIDI_StreamEvents(RAW|NORSTATUS)`, `SysEx` est écarté dans `MidiCommOutBass`, et `BASS_ChannelSetSync(BASS_SYNC_STALL=6)` sert uniquement à étendre le tampon (`+4 ms`) sans jamais charger `BASS_ChannelGetPosition`.
- **Correction de RECON 009 `C15` (Horloge QPC) :** `FUN_14039406c` est `__security_init_cookie` (CRT). L'horloge musicale réelle repose sur `FUN_14038f360` (`QPC`) + `FUN_14038f37c` (`QPF`) → `FUN_1400063b0` (`steady_clock::now()`) → `FUN_1400bdb50` (`60000000 / bpm`, curseur figé en pause) — 100 % QPC pur.
- **Mise à jour vs documentation historique (R3) :** En v10.9 (`FUN_140018090`), `Gameplay.NoteWindowUs = 400000` (400 ms) et `NoteWindowUsAfterFirst = 30000` (30 ms) (contre `165/95 ms` dans un ancien changelog) ; `184` morceaux intégrés.
- **Clavier, étiquettes et accords (R2) :** Coordonnées internes en millitouches (`0..52000`), proportions physiques standard (22,5 mm / 13 mm / 148 mm) ; dictionnaire fermé de 182 étiquettes rasterisées via GDI+ HiDPI (`Label_win32.cpp`) ; détection d'accords par table O(1) de 4096 entrées (`2^12`), **sans notation slash-bass (`C/E`)**.
- **Persistance et bibliothèque (R3) :** Modèle hybride SQLite 3 WAL (`users`, `settings WITHOUT ROWID`, `recorded_tracks`, `recorded_events`) + XML (`scores` sur 15 champs, `songProgressCache`, `recentSongs`, `bookmarks2`, `folders`, `fingers`) + index SQLite `:memory:` FTS4 (`NATNOCASE`, MD5, 10 index) ; progression calculée comme la **moyenne des 3 meilleures tentatives** (`FUN_140256190`).
- **Configuration, thèmes, raccourcis et i18n (R4) :** 157 clés en 4 couches (défauts → `machine` → SQLite `settings` → `override`) ; `Graphics.ReduceMotion` interroge `SPI_GETCLIENTAREAANIMATION (0x1042)` ; thèmes XML validés contre les jetons par défaut ; raccourcis fusionnés `default_bindings` + `bindings` ; i18n XML avec repli automatique en anglais (expliquant les chaînes non traduites dans les captures).
- **Inconnues assumées `[DESCONHECIDO]` (sans blocage clean-room) :** Contenu binaire des 7 motifs `beat*` dans `.rsrc`, call-sites individuels des 6 flags MIDI, 5 décalages `blackOffsetMm`, algorithme `AutoShiftToBestOctave`, traitement CC64 dans l'arbre d'accords, boucle hit/miss interne de `PlayingState::Update`, poids de `FUN_140255f40`, encodage MIDI interne dans `<Binding>`.

---

## 3. Matrice de traçabilité (Fronts × Captures × Roadmap)

| Front GRILL 003 | Captures | État `main` (`M0`) `[OBS]` | Cible v1 (M0–M5) / Phase 2 (M6+) |
|---|---|---|---|
| **1. UX / Modes / Free Play** | `IMG 1, 5, 6, 7` | Hors M0 | **v1 :** Free Play épuré, `Watch & Listen`, `Melody`, `Rhythm` ; **Phase 2 :** `Recital`, enregistrement. |
| **2. Clavier & Théorie** | `IMG 6, 7, 9, 10` | `PianoState`/`ActiveChord` dans `rp-core` | **v1 :** `rp-core::theory`, zoom simple 88/plage, étiquettes `None`/`English` (M1), `VirtualKeyboard` scancode, `ChordDetector` slash-bass + CC64 (M5) ; **Phase 2 :** solfège, degrés, préréglages étendus. |
| **3. MIDI & Instruments** | `IMG 2, 5, 6` | `rp-midi` (`midir` entrée unique, sans `0xC0`/`0xE0`) | **v1 :** `ProgramChange`, `PitchBend`, `PianoState` par canal (Canal 9 GM), `PedalState(u8)`, synthé interne ; **Phase 2 :** MIDI-out, Key Lights (`D8`), `SysEx`, `BankSelect`. |
| **4. Moteur musical** | `IMG 6, 8` | `Clock`/`FakeClock`, `mpsc::sync_channel` | **v1 :** `TempoMap`, `MusicalClock` monotone (sans PLL), métronome clic simple (`TimeSignature`), SPSC lock-free ; **Phase 2 :** 7 motifs batterie, enregistreur `.mid`. |
| **5. Apprentissage & Évaluation** | `IMG 1, 3` | Hors M0 | **v1 :** `Evaluator` pur dans `rp-core`, `CC64` strict en évaluation / libre en audio, `HandAssigner`, `SessionFact` ; **Phase 2 :** `Recital`, graphiques top-3. |
| **6. Paramètres & Accessibilité** | `IMG 2, 3, 10` | Docs trilingues, pas d'UI desktop | **v1 :** WCAG AA 4.5:1, jetons `VisualRole`, `Reduce Motion`, navigation clavier, clés i18n typées (+35 %) ; **Phase 2 :** multi-touch complet, WCAG AAA, i18n complet 3 langues. |
| **7. Bibliothèque & Licences** | `IMG 4` | `laravel/` 0.2.0 (`/version`) | **v1 :** scanner `.mid/.midi`, clé double `file_sha256` + `chart_fingerprint`, catalogue DP/CC0 + gate CI ; **Phase 2 :** `MusicXML`/`.kar`. |
| **8. Architecture** | Toutes | `engine/` MIT + `unsafe_code="forbid"` + `deny.toml` | Voir [ADR 0006](../../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md). |
| **9. Identité visuelle** | Toutes | Ouverte | Découplée via `VisualRole` (`DEC-11`), zéro copie Synthesia. |
| **10. Roadmap** | Toutes | M0/R01 fait ; M0/R02 physique en attente | Voir [Roadmap révisée](01-revised-roadmap.md). |

---

## 4. Révision critique de l'architecture et décisions approuvées (`DEC-01`–`DEC-11`)

1. **`DEC-01` (`D2-UI`) :** `egui`/`eframe` (`wgpu`) derrière `rp-render` 100 % données, conditionné à un **spike technique de 2 jours** (AccessKit + navigation clavier, retour ligne/expansion +35 % i18n, 60 fps soutenus).
2. **`DEC-02` (`D3`) :** Maintien de `unsafe_code = "forbid"` et de `deny.toml` strict dans `engine/` ; audit de `rustysynth` (licence, MSRV, dépendances transitives) et benchmark CPU/qualité derrière `trait SynthEngine` avant toute exception FFI/LGPL.
3. **`DEC-03` (`D9`) :** 1 SoundFont `.sf2` sous licence permissive auditée + catalogue initial strictement DP/CC0 validé par manifeste et gate CI.
4. **`DEC-04` (`D12`/`XXX-3`) :** Architecture **local-first SQLite 3 (WAL)** derrière `trait SessionSink`. En v1, `laravel/` agit exclusivement comme distributeur de catalogue DP/CC0 et récepteur *append-only* unidirectionnel de `SessionFact` (sans upload de `.mid` ni de chemins locaux).
5. **`DEC-05` (`D7`) :** M1 livre uniquement `None` et `English` (`C/C#/D`) ; solfège, degrés et octaves reportés post-M4.
6. **`DEC-06` (Théorie) :** `ChordDetector` avec slash-bass (`C/E`) activé par défaut (désactivable) et `MinorSolfegeMode::LaBased`.
7. **`DEC-07` (MIDI/Métronome v1) :** Entrée MIDI + synthé interne + métronome clic simple en v1 ; MIDI-out, Key Lights (`D8`), `SysEx`, `BankSelect`, enregistreur multipiste et motifs batterie en Phase 2.
8. **`DEC-08` (`D11`) :** `Watch & Listen`, `MelodyPractice` (`CC64` strict en évaluation, libre en synthèse) et `RhythmPractice` → `SessionFact` en v1 ; `Recital`, `MusicXML` et graphiques avancés en Phase 2.
9. **`DEC-09` (`D13`) :** Zéro `unsafe` (`ADR 0005`), sans `timeBeginPeriod` tant que le banc physique MPK ne prouve pas un jitter pénalisant.
10. **`DEC-10` (`D6`/`XXX-4`) :** CI continu 3 OS (`ADR 0005`), QA/release RT initiale Windows en v1, profils locaux anonymes (auth distante optionnelle uniquement en M5).
11. **`DEC-11` (Identité visuelle) :** Strictement ouverte et découplée via `VisualRole` jusqu'à une session dédiée de Design.

### Exigences transversales de sécurité et robustesse
- Parseur MIDI défensif (limites strictes taille/pistes/événements, zéro `unwrap()`, fuzzing CI).
- Plafond de rectangles par trame dans `SceneFrame` contre les fichiers « Black MIDI ».
- Protection contre les boucles de liens symboliques dans le scanner de dossiers.
- Confidentialité de synchronisation : `chart_fingerprint` + métriques agrégées uniquement.
