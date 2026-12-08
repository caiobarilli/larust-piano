> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-001/07-open-decisions.md) · [English (US)](../../../en-US/planning/grill-001/07-open-decisions.md) · [繁體中文](../../../zh-TW/planning/grill-001/07-open-decisions.md)

# GRILL 001 — Décisions ouvertes (pour le Maintainer)

Aucune décision architecturale définitive n'a été prise lors de cette session (contrainte). Liste priorisée.

## Bloquantes (à trancher avant toute implémentation)

| # | Décision | Options | Recommandation de la table | Résolution ? |
|---|---|---|---|---|
| D1 | **Produit commercial ?** | commercial / non commercial / indéfini | conditionne les licences de TOUS les moteurs (BASS payant ; FluidSynth LGPL ; oxisynth LGPL ?) | EN ATTENTE |
| D2 | **UI du jeu : fenêtre native Rust ou web ?** | native / web / hybride | critique : si web, la « facade Rust » devient un protocole formel — à documenter | EN ATTENTE (bloque la frontière Laravel↔Rust) |
| D3 | **Moteur de synthèse** | BASS (FFI) / oxisynth / FluidSynth FFI / TinySoundFont / maison | MAIS avant : **vérifier la licence réelle d'oxisynth** (T5, risque juridique) | EN ATTENTE (dépend de D1) |
| D4 | **Backend MIDI de la v1** | WINMM / WinRT / cross-platform | la critique a arbitré le socle WINMM comme cohérent ; Synthesia en maintient 3 derrière le trait | EN ATTENTE |
| D5 | **Banc de benchmark** | bare metal Windows (latence) + Docker 4/6 Go (débit/mémoire uniquement) | consensus post-critique : la latence NE SE MESURE PAS dans Docker | EN ATTENTE |

## Importantes (définissent le périmètre de la v1)

| # | Décision | Question d'origine |
|---|---|---|
| D6 | macOS/Linux dans le périmètre de la v1 ? | MIDI Eng / Graphics |
| D7 | Étiquettes/partition dans le MVP ? | Graphics |
| D8 | Clavier lumineux (MIDI-out) en v1 ? | MIDI Eng (Synthesia dispose de `MidiCommOutWindows`) |
| D9 | Soundfonts utilisateur = requis ? Ou SF2 embarqué ? | Audio Eng |
| D10 | Latence cible e2e : 10 ms ou moins (backend exclusif) ? | Audio/Perf |
| D11 | Métriques de profil en v1 (3–4 proposées : rythme/mélodie/total) | Architect (C16 éclaire le schéma) |
| D12 | Acceptez-vous un PoC d'IPC (pipe) avec latence mesurée avant de figer ? | Architect/Perf |
| D13 | `timeBeginPeriod` : mesurer avant d'écarter ? | critique T6 (C9 = preuve d'usage) |
| D14 | Matériel minimal cible ? | Perf Eng |

## Lacunes de connaissance empêchant de décider
- Sémantique de l'horloge musicale de Synthesia (lacune 3 doc 07) — notre choix retenu : QPC commande, le flux corrige.
- Usage de l'audio comme « source de vérité » — réfuté comme preuve, subsiste uniquement comme hypothèse.
- Licence/origine d'oxisynth — NON vérifiée durant cette session (personne n'a ouvert le dépôt).
- Nombre réel de voix simultanées de BASSMIDI sur le matériel cible — aucune mesure.
- Gestion du hot-plug de périphériques dans Synthesia — aucune preuve.

## Sujets d'investigation en suspens (prochaines Grill Sessions)
1. Benchmark physique MIDI→son avec le MPK (nécessite la participation du Maintainer pour jouer des touches).
2. Vérification des licences des candidats de synthèse (D3).
3. PoC d'IPC (D12) avec les objectifs du doc 05.
4. Évaluation ciblée de Synthesia : comparaison attendu×réalisé (`evaluator`) — décompilation autorisée en attente d'une nouvelle session.
