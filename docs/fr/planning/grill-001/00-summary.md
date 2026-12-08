> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-001/00-summary.md) · [English (US)](../../../en-US/planning/grill-001/00-summary.md) · [繁體中文](../../../zh-TW/planning/grill-001/00-summary.md)

# GRILL 001 — Synthèse consolidée

Date : 2026-12-04 | Coordinateur : OpenCode — GLM-5.3 Flash | Modèles : 100 % `opencode-go/glm-5.3-flash` (vérifié via le catalogue `opencode.models`, statut « active » ; sans fallback).

## Participants
MIDI Engineer, Audio Engineer, Graphics Engineer, Software Architect, Performance Engineer (sous-agents `general`, tous GLM-5.3 Flash) + Devil's Advocate (session de critique) + coordinateur. Tous ont étudié `docs/research/synthesia/` (RECONs 001–009) avant de formuler leurs propositions.

## Validation MIDI réelle (exécutée avant la délégation — Windows 11 24H2)
- AKAI MPK Mini Mk II : USB `VID_09E8&PID_0045` (interface MI_01), Status OK, pilote Microsoft USB MIDI class-compliant.
- Windows MIDI Services (MIDI 2.0/WinRT) actif sur l'hôte (endpoint MidiEndpoint + 2 endpoints MMDEVAPI).
- WinMM : 1 IN (« MPK Mini Mk II »), 2 OUT (« Microsoft GS Wavetable Synth », « MPK Mini Mk II »).
- Capacité à recevoir des événements : port d'entrée existant et activé. Le test d'événement réel (touche enfoncée) requiert la participation du Maintainer — non nécessaire lors de cette session.

## Consensus techniques (ayant survécu à la critique)
1. **Séparation des responsabilités** : Laravel = catalogue, profils, progression, statistiques, API web ; Rust = temps réel (MIDI, synthèse, horloge, rendu, évaluation) et hot path sans PHP (GC interdit sur le chemin audio ; communication par file idempotente).
2. **Contrat unique d'événement MIDI** (`MidiEvent`) + trait de backend + backend de loopback pour les tests ; machine à états des notes/pédales AU-DESSUS du contrat d'événements (correction issue de la critique — un « accord » n'est pas une coalescence temporelle).
3. **Horloge** : horloge monotone (de type QPC) injectable qui commande ; la position du flux audio corrige (ne commande pas) — résolution par preuve (C15 ; lacune 3 du doc 07).
4. **Synthèse événementielle** avec SF2/SF3, synthétiseur intégré remplaçable avec dégradation gracieuse et contrôle de version (version gate, concept C13).
5. **Rendu en couches + culling temporel + batching** ; cache de texte ; catalogue hors du frame path (leçons publiques 10.9/10.8) ; 60 fps avec VSync conditionnel + fallback.
6. **Testabilité** : horloge injectable, MIDI loopback, moteur de rendu offscreen, synthétiseur headless.
7. **Coupes anti-complexité v1** : 1 backend MIDI, fail-fast du synthétiseur, 1 SF2, pas de Bluetooth/réseau/MIDI 2.0, 3–4 métriques de profil.
8. **Benchmarks** : latence sur bare metal Windows avec MIDI physique ; Docker 4/6 Go uniquement pour le débit et la mémoire.

## Divergences (non résolues — voir 07-open-decisions.md)
- 64 vs 128 voix ; WinRT vs WINMM en v1 (T1) ; `tick_µs` vs position de flux comme ancre (T3) ; fenêtre native vs web pour le jeu (T8, bloque la frontière) ; « l'audio comme source de vérité » (rétrogradé au rang d'hypothèse par la critique).

## Propositions architecturales (consolidées)
Modules Rust : `midi-input`, `sequencer` (trait Clock), `synth-out`, `evaluator` → faits agrégés → Laravel `progress`. Facade Rust à nombre réduit de commandes ; IPC par pipe/binaire avec PoC de latence avant de figer ; gRPC/FFI écartés en v1 (sous réserve de T8).

## Risques et bloqueurs
- **Risque juridique** : licence d'oxisynth NON vérifiée (T5) — bloque le choix du moteur de synthèse (D3).
- **BASS** : licence commerciale payante — veto probable (dépend de D1).
- **Objectifs de latence** : sans banc de test bare-metal, ce ne sont que des aspirations (D5).
- **Frontière Laravel↔Rust** : bloquée par T8 (D2).
- Lacunes de connaissance sur Synthesia (boucle de rendu, evaluator, horloge musicale interne) — doc 07/00.

## Décisions exigeant l'approbation du Maintainer
D1–D14 dans 07-open-decisions.md (4 bloquantes : D1 commercial ?, D2 UI native/web ?, D3 moteur de synthèse après vérification de licence, D4 backend MIDI v1, D5 banc de test).

## Consommation globale de la session
- Appels MCP REA : **0** (la session n'a pas utilisé REA ; 1 appel `opencode.models` pour vérifier le modèle — hors REA).
- Sous-agents : 6 (5 spécialistes + 1 Devil's Advocate), tous GLM-5.3 Flash.
- Outils locaux (lecture) : Get-PnpDevice/registry (MIDI), Add-Type winmm (énumération des ports, lecture seule), écriture de 8 documents.
- Temps : ~50 min sur 60. Tokens : non mesurables en interne (comptage par appels/sous-agents).
- Dette du RECON 009 (~74/60 appels) non répétée : cette session a consommé zéro appel REA.

## Documents produits (docs/planning/grill-001/)
00-summary.md | 01-midi.md | 02-audio.md | 03-graphics.md | 04-architecture.md | 05-performance.md | 06-critical-review.md | 07-open-decisions.md

Les sous-agents proposent. Le coordinateur consolide. Le Maintainer décide.
STOP — en attente du Maintainer.
— OpenCode — GLM-5.3 Flash
