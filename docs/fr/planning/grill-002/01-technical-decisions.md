> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-002/01-technical-decisions.md) · [English (US)](../../../en-US/planning/grill-002/01-technical-decisions.md) · [繁體中文](../../../zh-TW/planning/grill-002/01-technical-decisions.md)

# GRILL 002 — Décisions techniques D1–D14 (recommandations motivées)

Sources : vérification officielle du 04/12/2026 (crates.io/GitHub/sites officiels — 03-dependency-matrix.md), RECONs 001–009, critiques de GRILL 001/002. Rien n'est approuvé unilatéralement : l'approbation se fait dans 09-maintainer-approval.md.

## D1 — Commercialisation : portfolio non commercial (prémisse)
- Conséquence juridique : BASS/BASSMIDI (un4seen) est **gratuit pour un usage non commercial** (confirmé sur le site officiel) ; toutefois il dépend d'un formulaire/d'une licence du fournisseur et c'est un binaire fermé.
- **Veto STRATÉGIQUE recommandé** (et non juridique) : un binaire fermé verrouille un éventuel avenir commercial ; reprendre le moteur de Synthesia contredit la prémisse « implémentation propre et indépendante ».
- Alternative écartée : utiliser BASS parce qu'il est gratuit — motif : dépendance à un binaire fermé + avenir commercial verrouillé (coût de migration précoce).
- XXX : si le Maintainer a une réelle intention de commercialiser à l'horizon du projet, le consigner ici.

## D2 — UI du jeu : fenêtre native Rust (egui/eframe)
- Justification : « PHP jamais dans le hot path » n'est vrai que si le jeu reste HORS de la pile web ; une WebView réintroduirait un pont JS+HTTP sur le chemin critique (T8 de GRILL 001) ; egui fournit nativement texte/DPI/cache de polices (D7 peu coûteux).
- Alternative écartée : WebView/web — motif : latence de frame + protocole formel nécessaire (analyse GRILL 001, critique 8).
- Laravel reste une plateforme web séparée (catalogue, profils, progression).

## D3 — Moteur de synthèse : FluidSynth 2.4.8 via DLL, liaison dynamique
- Vérifié : LGPL-2.1-or-later ; série stable 2.4.8 (août 2025), 2.5.2 (déc. 2025) ; maturité TRÈS ÉLEVÉE ; la liaison dynamique permet une utilisation même dans un produit fermé (obligations : mentionner la LGPL, permettre le remplacement de la bibliothèque, distribuer la DLL).
- **oxisynth** : LGPL-2.1 héritée (indice d'œuvre dérivée de FluidSynth), 0.1.0, mainteneur unique — maturité insuffisante et risque juridique non levé (T5 ouverte : personne n'a vérifié la dérivation dans le code). Reclassé : EXPÉRIENCE de M2 derrière `trait SynthEngine`, conditionnée à la vérification du dépôt.
- **TinySoundFont** : MIT, mais sans reverb/chorus intégrés et DSP simplifié — défaut de qualité audible pour le piano. ÉLIMINÉ.
- BASS : voir D1 (veto stratégique).
- Alternative écartée : synthèse maison — motif : coût élevé, un portfolio n'a pas besoin de réinventer le SF2 (simplicité).

## D4 — Backend MIDI : midir 0.11.2 (MIT), WinMM en v1
- Vérifié : MIT ; depuis 2015, ~642k téléchargements/an ; features winrt/WinMIDI2 ; couvre WinMM/WinRT/CoreMIDI/ALSA/JACK/WebMIDI.
- Justification : 1 crate couvre Windows aujourd'hui et les autres OS plus tard ; Synthesia maintient 3 backends (C6) — nous maintenons le trait et 1 backend.
- Écarté : binding WinMM maison (duplique midir sans gain) ; nouveaux MIDI Services (Midi2) — AUCUNE crate disponible aujourd'hui (vérifié) ; WinRT via feature en phase 2.

## D5 — Banc de benchmark : double
- Bare metal Windows + MPK réel : TOUT objectif de latence (la dégradation des timers en VM fausse le p99 ; l'audio null ne mesure pas l'e2e).
- Docker 4/6 Go : débit/mémoire/charge (catalogue, API, file) — jamais de latence musicale.
- Preuve : critique GRILL 001 point 3 + Performance GRILL 002.

## D6 — Plateformes : Windows-only en v1
- Les traits du domaine (MidiBackend, SynthEngine, Clock, scène) garantissent la réutilisation ; **midir-Android NON VÉRIFIÉ** — vérification d'un après-midi exigée avant toute décision mentionnant le mobile.
- Écarté : cross-platform en v1 — coût sans public (portfolio), le mobile est un « futur envisageable » (prémisse fantôme tant que X4 n'est pas vérifié).

## D7 — Labels en v1 ; partition en phase 2
- egui fournit les labels gratuitement (cache de polices — leçon 10.9 de Synthesia) ; la partition exige un parseur MusicXML (une épopée entière ; Synthesia 10.8 admet lui-même ne pas exploiter les informations supplémentaires).

## D8 — Clavier lumineux : phase 2
- v1 : mise en surbrillance des touches à l'écran ; midiOut vers le matériel uniquement à partir de M5+ (le MPK est testable sans cela).

## D9 — Soundfont : 1 SF2 embarqué + surcharge par configuration
- FluidR3_GM cité comme candidat — **licence du SF2 NON VÉRIFIÉE** : vérification obligatoire avant embarquement.
- Soundfonts utilisateur : phase 2 (UI de gestion = portée supplémentaire).

## D10 — Latence : budget e2e par segment (hypothèses de banc)
- MIDI-in→événement ≤1 ms | planification→synthèse ≤1 ms | buffer ≤8 ms ⇒ nominal ≤10 ms, p99 ≤16 ms (1 frame), plafond 20 ms.
- Le rendu de frame tourne sur un thread parallèle (ne concurrence pas l'e2e).
- **Ce sont des hypothèses à calibrer en M0** — calibrer d'abord la latence propre du MPK (sinon le contrôleur paie la note à la place de l'application). Recommandation du DA 2 adoptée : renommées d'« objectifs » en « hypothèses de banc ».

## D11 — Métriques v1 : rythme, mélodie, nombre total de morceaux
- Le schéma de C16 (Synthesia : statRhythm/statMelody/statTotalSongs/statFirstSong/statNotesHeld/statTotalNotes/statRecital) informe le modèle ; la v1 enregistre 3 métriques et laisse le schéma prêt.

## D12 — PoC de pipe : ANNULÉ
- D2=native élimine le 2e processus du hot path. Contrat Laravel↔Rust = 2 endpoints HTTP JSON versionnés : GET catalogue/profils ; POST faits de session (idempotent, déduplication par session_id, en fin de pratique). Hors ligne sans catalogue = mode pratique avec SF2 embarqué (décision documentée).

## D13 — timeBeginPeriod : A/B apparié avant d'écarter
- Preuve C9 : Synthesia l'utilise. Protocole : 60 s ON vs OFF, même machine/charge ; métriques : jitter de réveil, jitter du callback MIDI, e2e p99 ; écarter seulement si delta <10 % de la variance.

## D14 — Matériel minimal : XXX
- Information personnelle du Maintainer (ordinateur portable actuel). Impacte uniquement la calibration, pas l'architecture.
