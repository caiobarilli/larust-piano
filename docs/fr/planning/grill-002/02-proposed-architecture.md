> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-002/02-proposed-architecture.md) · [English (US)](../../../en-US/planning/grill-002/02-proposed-architecture.md) · [繁體中文](../../../zh-TW/planning/grill-002/02-proposed-architecture.md)

# GRILL 002 — Architecture proposée

Prémisses : PHP hors de l'application (Laravel = plateforme web séparée par processus) ; implémentation propre ; simplicité ; mobile futur conditionné (pas une prémisse active).

## Workspace Rust (application desktop native, binaire unique)

| Crate | Responsabilité | Décisions liées |
|---|---|---|
| `rp-core` | `MidiEvent` + machine à états des notes/pédale (CC64/66/67) + `evaluator` (attendu×réalisé → faits) + **trait `Clock`** (style QPC fait autorité ; la position du flux ne fait que corriger) | D10, D11 ; lacune 3 du doc 07 de Synthesia = notre choix explicite |
| `rp-midi` | **trait `MidiBackend`** (enumerate/open_in/open_out/send/close) + backend midir-WinMM + loopback scripté (test) | D4, D6 |
| `rp-synth` | **trait `SynthEngine`** (init/version, chargement SF2, injection d'événements, rendu par bloc, headless/null) + FluidSynth-DLL (liaison dynamique) + null headless (fail-fast, concept C13) | D3, D9, D13 |
| `rp-render` | Scène DÉCRITE comme données (couches : fond→notes→clavier→labels) + culling temporel + batching → consommée par egui ; testable offscreen | D2, D7 ; critère d'élimination du rendu écrit avant M3 |
| `rp-app` | Fenêtre egui/eframe, configuration locale, assemblage, M0–M5 | D2 |

## Plateforme Laravel (séparée par processus)
- Catalogue de morceaux (import MIDI ; MusicXML en phase 2), profils, progression — source de vérité faisant autorité en SQL.
- Contrat avec l'application : **2 endpoints HTTP JSON versionnés** (champ `v`) : GET catalogue/profils ; POST faits de session (idempotent, déduplication par `session_id`, en fin de pratique). Aucun envoi note par note sur le réseau.
- **Hors ligne** : file locale APPEND-ONLY de faits bruts + synchronisation dès le retour en ligne. SANS cache de lecture et SANS SQLite comme seconde source de vérité (coupe X5/X6 du DA 2 — simplicité).

## Flux principaux
1. Périphérique (MPK, WinMM via midir) → `MidiEvent` → état notes/pédale → `evaluator`/`synth-out` (FluidSynth) → cpal (sortie) — le tout dans le processus Rust, threads séparés par domaine (audio/rendu/MIDI), file lock-free SPSC entre MIDI et audio.
2. Rendu : `Clock` → scène (culling par fenêtre temporelle) → egui peint → VSync du backend avec fallback par timer.
3. Fin de session : faits → POST Laravel (en ligne) ou file locale (hors ligne) → progression/écrans web.

## Persistance
- Faisant autorité : Laravel+SQL (catalogue, profils, progression).
- Application : configuration locale (périphérique, préférences, chemin de surcharge SF2) + file hors ligne append-only.

## Sécurité (portfolio public)
- Aucun secret embarqué ; aucune télémétrie ; téléchargements du catalogue via HTTPS depuis notre propre domaine ; aucun mécanisme d'activation (non commercial) ; mise à jour de l'application : hors v1 (installation manuelle). `Session/ID` généré dans l'application ; aucune donnée personnelle en dehors de l'alias de profil choisi par l'utilisateur.

## Testabilité
- `Clock` factice en CI ; loopback MIDI scripté ; synthétiseur headless (null) ; scène décrite comme données → assertions offscreen ; evaluator avec cas MIDI fixes (y compris pédale CC64 maintenue — correction de la critique A5).
- La CI ne touche ni au MPK ni au Docker de latence — cela reste sur la machine du Maintainer (08).
