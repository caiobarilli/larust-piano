> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-002/08-development-roadmap.md) · [English (US)](../../../en-US/planning/grill-002/08-development-roadmap.md) · [繁體中文](../../../zh-TW/planning/grill-002/08-development-roadmap.md)

# GRILL 002 — Feuille de route incrémentale v1

Chaque jalon se termine dans un état fonctionnel et testable. Aucune implémentation avant l'approbation du Maintainer (09).

## M0 — Banc de test et fondations
- Trait `Clock` (QPC monotone) + test avec horloge factice en CI.
- MIDI-in depuis le MPK réel (midir/WinMM) → journal des événements dans la console.
- **Calibration de la latence du MPK + A/B `timeBeginPeriod` (D13)** — premier banc physique.
- Critère de sortie : les événements du MPK s'affichent avec horodatage QPC ; les hypothèses D10 sont recalibrées avec des chiffres MESURÉS.

## M1 — Clavier à l'écran
- Fenêtre egui ; clavier dessiné ; les touches s'allument sur NoteOn/Off du MPK (sans audio).
- Scène sous forme de données (`rp-render`) déjà séparée de la couche de peinture.
- Critère : jouer sur le MPK allume la bonne touche en <1 frame.

## M2 — Son (moteur de synthèse)
- `trait SynthEngine` + FluidSynth-DLL (liaison dynamique) + SF2 embarqué (licence vérifiée — R3) + headless/null.
- Jouer une note sur le MPK produit du son via le buffer cpal ; fail-fast avec message explicite si la DLL/le SF2 ne charge pas (concept C13).
- Critère : e2e p99 mesuré (non aspiré) et enregistré dans `docs/planning/benchmarks/`.
- *Expérience optionnelle* : oxisynth derrière le trait — UNIQUEMENT après vérification T5.

## M3 — Notes qui tombent
- Séquenceur simple (fichier MIDI → événements planifiés par `Clock`) + scène FallingNotes (culling temporel) + horloge musicale ; rendu dense mesuré.
- **Critère d'élimination du rendu (écrit avant M3)** : si le peintre choisi ne tient pas 60 fps sous la charge cible, remplacer UNIQUEMENT la couche de peinture (`rp-render` reste des données).
- Critère de sortie : morceau joué avec notes qui tombent synchronisées à l'audio (correction, pas commande — T2).

## M4 — Mode mélodie + evaluator
- Horloge mettable en pause (attente de la note) ; evaluator (attendu×réalisé, avec état de pédale) → faits (rythme, mélodie, total).
- Benchmarks « pianiste le plus rapide » et « orchestre virtuel » (banc A).
- Critère : une session de pratique génère des faits exacts sur les fixtures de référence.

## M5 — Plateforme Laravel
- Catalogue + profils ; POST de faits (idempotent) ; écrans web de progression ; file hors ligne append-only.
- Déploiement via Terraform (pipeline infra indépendant).
- Critère : pratiquer hors ligne → les faits se synchronisent ; la progression est visible sur le web.

## Phase 2 (explicitement hors v1)
Partition/MusicXML, clavier lumineux physique, soundfonts utilisateur avec UI, backend WinRT/WinMIDI2, réseau/store de l'application, statistiques fines (C16 complet), mobile (après vérification midir-Android).
