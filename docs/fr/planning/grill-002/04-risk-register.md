> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-002/04-risk-register.md) · [English (US)](../../../en-US/planning/grill-002/04-risk-register.md) · [繁體中文](../../../zh-TW/planning/grill-002/04-risk-register.md)

# GRILL 002 — Registre des risques

| ID | Risque | Prob. | Impact | Mitigation proposée | Responsable |
|---|---|---|---|---|---|
| R1 | **T5 (oxisynth LGPL/dérivation)** mal résolue oblige à changer de moteur en cours de feuille de route | Moyenne | Élevé | `trait SynthEngine` + décision AVANT M2 ; oxisynth uniquement en expérience | Maintainer |
| R2 | FluidSynth-DLL : distribution de la DLL + obligations LGPL oubliées | Moyenne | Moyen | Checklist de conformité (mentionner la LGPL, permettre le remplacement, distribuer la DLL) dans le pipeline de release | Architect |
| R3 | Licence du SF2 embarqué (FluidR3_GM) non vérifiée | Faible | Élevé | Vérifier AVANT d'embarquer (D9) ; alternative : un autre SF2 à licence documentée | Maintainer |
| R4 | egui ne tient pas une scène dense (hypothèse non mesurée) | Moyenne | Moyen | Critère d'élimination du rendu ÉCRIT avant M3 ; `rp-render` comme données permet de remplacer la peinture | Graphics |
| R5 | midir-Android non viable → mobile futur compromis | Inconnue | Faible (v1) | Vérification d'un après-midi avant de mentionner le mobile dans toute décision (D6) | Architect |
| R6 | Latence réelle du MPK + pilote WinMM > hypothèses (D10) | Moyenne | Moyen | Calibration M0 d'abord ; buffer configurable ; WASAPI exclusif en repli | Perf |
| R7 | timeBeginPeriod nécessaire et oublié → jitter perceptible | Moyenne | Moyen | A/B apparié (D13) en M0 ; ON par défaut jusqu'à mesure | Perf |
| R8 | La file hors ligne diverge de Laravel | Faible | Moyen | Append-only sans merge ; déduplication par session_id ; synchronisation uniquement en ligne | Architect |
| R9 | Dérive de périmètre (partition, clavier lumineux, soundfonts utilisateur, réseau) | Élevée | Moyen | Feuille de route avec épopées explicitement en phase 2 (08) | Maintainer |
| R10 | FluidSynth sous Windows : build/DLL de la bonne version | Moyenne | Moyen | Utiliser les builds officiels ; épingler la version 2.4.8 en release ; le pipeline vérifie la présence de la DLL | Infra |
| R11 | BASS reconsidéré sans vérification des tarifs | Faible | Faible | Seulement si D1 passe en commercial : vérifier alors les tarifs au préalable (non vérifiés) | Maintainer |
| R12 | Breaking changes d'egui entre versions mineures bloquant les mises à jour | Moyenne | Faible | Épingler la version dans le lockfile ; mise à jour délibérée, jamais automatique | Architect |

## Bloqueurs actuels (avant implémentation)
1. Approbation du Maintainer sur les recommandations D1–D14 (09-maintainer-approval.md).
2. Vérification T5 d'oxisynth (uniquement si le Maintainer préfère oxisynth à FluidSynth).
3. Licence du SF2 à embarquer (D9).
4. D14 (matériel minimal) — XXX.
