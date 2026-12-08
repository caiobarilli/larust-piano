> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-002/00-summary.md) · [English (US)](../../../en-US/planning/grill-002/00-summary.md) · [繁體中文](../../../zh-TW/planning/grill-002/00-summary.md)

# GRILL 002 — Synthèse consolidée

Date : 2026-12-04 | Coordinateur : OpenCode — GLM-5.3 Flash | Sous-agents : 100 % `opencode-go/glm-5.3-flash` (garantie vérifiée ; sans fallback).

## Participants
Dependency Matrix Engineer (vérification officielle crates.io/GitHub/sites), Software Architect + Graphics Engineer (unifiés), Performance Engineer (tour 1) et Devil's Advocate (tour 2, critique finale). Base : `docs/research/synthesia/` (RECONs 001–009) + `docs/planning/grill-001/` (propositions NON traitées comme approuvées).

## Prémisses du Maintainer (contraignantes)
Laravel+Rust au cœur du projet ; **PHP n'intègre pas l'application** (Laravel = plateforme web séparée par processus ; PHP uniquement dans les benchmarks comparatifs) ; Synthesia = référence technique ; implémentation propre et indépendante ; portfolio professionnel (non commercial pour l'instant) ; Terraform + pipelines indépendants (app × infra) ; mobile futur envisageable ; AKAI MPK Mini Mk II réel ; simplicité.

## Recommandations consolidées D1–D14 (AUCUNE approuvée — voir 09-maintainer-approval.md)

| D# | Décision | Recommandation unique | Statut |
|---|---|---|---|
| D1 | Commercial ? | Portfolio non commercial (prémisse). BASS légalement gratuit pour un usage non commercial (confirmé sur le site), mais veto STRATÉGIQUE recommandé (binaire fermé, verrouille un futur commercial, reproduit le moteur de Synthesia) | Recommandation ; stratégie = XXX Maintainer |
| D2 | UI du jeu | **Fenêtre native Rust** (egui/eframe) ; Laravel hors du hot loop ; web pour catalogue/profils/progression | Recommandé |
| D3 | Moteur de synthèse | **FluidSynth 2.4.8 via DLL + liaison dynamique** (LGPL-2.1 confirmée, mature, haute qualité). oxisynth = expérience de M2 derrière un trait, UNIQUEMENT après vérification de T5 (œuvre dérivée) dans le dépôt. TinySoundFont ÉLIMINÉ (sans reverb/chorus = défaut audible). BASS = veto stratégique (voir D1) | Recommandé (divergence centrale résolue par le DA 2) |
| D4 | Backend MIDI | **midir 0.11.2 (MIT), backend WinMM en v1** ; WinRT via feature plus tard ; nouveaux MIDI Services (Midi2) SANS crate aujourd'hui — ne pas utiliser | Recommandé |
| D5 | Banc de test | Latence : bare metal Windows + MPK réel (participation humaine). Docker 4/6 Go : uniquement débit/mémoire | Recommandé |
| D6 | Plateformes | Windows-only en v1 ; portabilité uniquement via traits (MidiBackend, SynthEngine, Clock, scène) ; vérification midir-Android AVANT toute décision mentionnant le mobile | Recommandé |
| D7 | Labels/partition | Labels de notes en v1 (le texte est natif dans egui) ; partition = phase 2 | Recommandé |
| D8 | Clavier lumineux | Phase 2 (midiOut vers le matériel) ; v1 = mise en surbrillance des touches à l'écran | Recommandé |
| D9 | Soundfont | 1 SF2 embarqué + surcharge par configuration. **Vérifier la licence du SF2 choisi avant de l'embarquer** (FluidR3_GM : licence à confirmer — NON VÉRIFIÉ lors de ce tour) | Recommandé avec point en suspens |
| D10 | Latence | Budget e2e par segment : MIDI-in→événement ≤1 ms ; planification→synthèse ≤1 ms ; buffer ≤8 ms ⇒ nominal ≤10 ms, p99 ≤16 ms, plafond 20 ms. **Ce sont des hypothèses de banc (M0)**, pas des objectifs ; calibrer d'abord la latence propre du MPK | Hypothèses à calibrer |
| D11 | Métriques v1 | 3 : rythme, mélodie, nombre total de morceaux (le schéma C16 sert de référence ; statistiques fines en phase 2) | Recommandé |
| D12 | PoC de pipe | **ANNULÉ** (D2=native élimine le 2e processus du hot path). Contrat Laravel↔Rust réduit à 2 endpoints HTTP JSON versionnés : (1) récupération catalogue/profils, (2) envoi des faits de session en fin de pratique (idempotent, déduplication par session_id) | Résolu |
| D13 | timeBeginPeriod | A/B apparié (60 s ON vs OFF, même machine/charge) ; écarter seulement si delta <10 % de la variance (preuve C9 : Synthesia l'utilise) | Protocole approuvable |
| D14 | Matériel minimal | **XXX** (information personnelle du Maintainer ; n'affecte que la calibration, pas l'architecture) | XXX |

## Architecture proposée (résumé — détails dans 02)
Workspace Rust : `rp-core` (MidiEvent + état des notes/pédale + evaluator + trait Clock), `rp-midi` (trait MidiBackend + midir + loopback), `rp-synth` (trait SynthEngine + FluidSynth-DLL + headless/null), `rp-render` (scène décrite comme données → testable offscreen ; egui ne fait que peindre), `rp-app` (fenêtre). Laravel : catalogue, profils, progression (source de vérité SQL faisant autorité). Hors ligne : file locale APPEND-ONLY de faits bruts + synchronisation dès le retour en ligne (SANS cache de lecture, SANS seconde source de vérité — coupe du DA 2).

## Divergences du tour (résolues par consensus)
- **X1 (centrale)** : oxisynth vs TinySoundFont vs FluidSynth — résolue : FluidSynth-DLL, avec oxisynth conditionné à T5 et TinySoundFont éliminé.
- X7 : rejet de BASS sur la base de tarifs non vérifiés — reclassé : légalement OK pour la v1 non commerciale, veto stratégique (et non légal). Décision finale : XXX.
- X5/X6 : local-first écarté par la critique.

## Feuille de route (résumé — détails dans 08)
M0 (MPK + Clock sur bare metal, calibration) → M1 (clavier à l'écran) → M2 (FluidSynth+SF2 produit du son) → M3 (notes qui tombent ; **critère d'élimination du rendu écrit au préalable**) → M4 (mélodie + evaluator) → M5 (Laravel : catalogue + faits + progression).

## Consommation globale
Appels MCP REA : 0. Sous-agents : 4 (tous GLM-5.3 Flash). Webfetch/websearch officiels : effectués par les sous-agents (matrice de dépendances). Durée : ~45 min sur 60. Tokens : non mesurables en interne.

Documents : 00-summary.md, 01-technical-decisions.md, 02-proposed-architecture.md, 03-dependency-matrix.md, 04-risk-register.md, 05-testing-strategy.md, 06-benchmark-strategy.md, 07-infrastructure.md, 08-development-roadmap.md, 09-maintainer-approval.md.
Les sous-agents enquêtent et débattent. Le coordinateur consolide. Le Maintainer approuve. STOP.
— OpenCode — GLM-5.3 Flash
