> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-003/01-revised-roadmap.md) · [English (US)](../../../en-US/planning/grill-003/01-revised-roadmap.md) · [繁體中文](../../../zh-TW/planning/grill-003/01-revised-roadmap.md)

# GRILL 003 — Roadmap révisée M0–M5 et périmètre Phase 2

- **Référence :** Délibérations `DEC-01` à `DEC-11` ([ADR 0006](../../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md), [ADR 0007](../../../../.ai/adr/0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md)) et [Dossier GRILL 003](00-dossier.md).
- **Principe :** Tranches verticales testables, périmètre v1 maîtrisé (sans inflation silencieuse), noyau `rp-core` 100 % headless et `unsafe_code = "forbid"`.

---

## 1. Jalons v1 (M0–M5)

| Jalon | Périmètre approuvé v1 | Critère de sortie objectif |
|---|---|---|
| **M0 (R01–R02)** *(en clôture)* | `rp-core`, `rp-midi` (`Loopback` + `MidirBackend`), `rp-midi-probe`, CI 3 OS (`ADR 0005`), banc physique Windows + AKAI MPK Mini Mk II (`D10`/`D13`). | Mesures bare metal p50/p99 enregistrées dans `docs/*/benchmarks/m0-calibration.md`. |
| **M1 (R03–R04)** — *Clavier et Free Play visuel* | **Spike 2 jours `DEC-01`** (`egui`/`eframe` `wgpu` : AccessKit/clavier + retour ligne +35 % i18n + 60 fps). Évolution `rp-core` (canaux + Canal 9 GM, `ProgramChange`, `PitchBend`, `PedalState(u8)`, `rp-core::theory` base) ; `rp-render` (`VisualRole` ouvert, zoom simple 88/plage, étiquettes `None`/`English` — `DEC-05`) ; `VirtualKeyboard` par scancode physique. | La MPK ou le clavier PC allume les touches en < 1 trame ; spike `DEC-01` validé. |
| **M2 (R05–R06)** — *Synthèse et Free Play sonore* | Audit `rustysynth` (licence, MSRV, arbre transitif) + benchmark CPU/qualité derrière `trait SynthEngine` (`DEC-02`) ; `NullSynth` headless ; ring-buffer **SPSC lock-free** MIDI→audio ; `cpal` ; 1 SF2 permissif audité (`DEC-03`). | Free Play audible avec latence e2e p99 mesurée sur bare metal Windows (`DEC-10`). |
| **M3 (R07–R08)** — *Séquenceur, Falling Notes et Métronome* | Parseur MIDI défensif (limites strictes, zéro `unwrap()`, fuzzing) ; `TempoMap` + `MusicalClock` monotone (sans PLL) + `latency_offset_us` ; `FallingNotes` avec culling temporel et plafond de rectangles ; métronome clic simple (`TimeSignature`, `DEC-07`) ; benchmark 60 fps. | Un `.mid` joue synchronisé avec notes tombantes à ≥ 60 fps constants et métronome aligné. |
| **M4 (R09–R10)** — *Pratique guidée et Bibliothèque locale* | `Watch & Listen` + `MelodyPractice` (`CC64` strict en évaluation, libre en synthèse — `DEC-08`, `SilenceOnPause`) ; `HandAssigner` (MG/MD/Deux mains) ; scanner local `.mid/.midi` (protection symlink, clé double `file_sha256` + `chart_fingerprint`) ; catalogue initial DP/CC0 + gate CI (`DEC-03`) ; `trait SessionSink` + SQLite 3 WAL local-first (`DEC-04`). | Pratique complète 100 % hors-ligne avec bibliothèque locale et persistance SQLite WAL. |
| **M5 (R11–R12)** — *Rythme, Accords, Progression et `laravel/`* | `RhythmPractice` (`DEC-08`) + `SessionFact` + progression de base ; `ChordDetector` avec slash-bass (`C/E`) ON par défaut + CC64 (`DEC-06`) ; `laravel/` distributeur de catalogue DP/CC0 + récepteur *append-only* unidirectionnel de `SessionFact` sans chemins locaux (`DEC-04`, auth optionnelle `DEC-10`) ; déploiement Terraform. | Fonctionnement 100 % hors-ligne + synchronisation unidirectionnelle et catalogue web opérationnels. |

---

## 2. Périmètre explicitement reporté en Phase 2 (M6+)

- **Modes & pédagogie :** `Recital`, graphiques avancés (courbes top-3), télémetrie fine note-à-note (`C16` complet), `AutoShiftToBestOctave`.
- **Théorie & étiquettes (post-M4 / Phase 2) :** Solfège fixe et mobile (`MinorSolfegeMode::LaBased` par défaut — `DEC-06`), degrés de la gamme (`1/2/3`), octaves, 2e onglet d'étiquettes, préréglages de zoom étendus (`18`/`25`/`49`/`61`/`76`/`Custom`).
- **MIDI & Audio :** `MidiOutputBackend` externe, Key Lights (`D8`), `SysEx`, `BankSelect`, enregistreur multipiste `.mid`, 7 motifs de batterie au métronome, SoundFonts utilisateur avec UI, PLL (uniquement si piste audio pré-enregistrée).
- **Formats & UX :** `MusicXML`/`.kar`/partition, multi-touch complet (accords 5 doigts), WCAG AAA, finalisation des 3 langues sur l'UI desktop, support QA/release RT Linux/macOS complet et mobile (iOS/Android).
- **Design :** Identité visuelle dédiée (`DEC-11`), branchée sur les jetons `VisualRole` existants.
