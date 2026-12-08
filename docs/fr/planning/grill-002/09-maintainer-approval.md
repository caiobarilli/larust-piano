> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-002/09-maintainer-approval.md) · [English (US)](../../../en-US/planning/grill-002/09-maintainer-approval.md) · [繁體中文](../../../zh-TW/planning/grill-002/09-maintainer-approval.md)

# GRILL 002 — Approbations en attente du Maintainer

Rien ci-dessous n'est approuvé. Cochez ✔/✘ ou répondez dans les XXX.

## Bloqueurs d'implémentation
| # | Décision | Recommandation de la table | Votre approbation |
|---|---|---|---|
| A1 | D1 : portfolio non commercial MAINTENANT ; BASS écarté par veto STRATÉGIQUE (et non juridique) | Oui/Non | XXX |
| A2 | D2 : jeu dans une fenêtre NATIVE Rust (egui/eframe) ; Laravel uniquement pour la plateforme web | Oui/Non | XXX |
| A3 | D3 : FluidSynth 2.4.8 via DLL (LGPL, liaison dynamique) comme moteur v1 ; oxisynth = expérience conditionnée à T5 ; TinySoundFont éliminé | Oui/Non | XXX |
| A4 | D4 : midir (WinMM) en v1 | Oui/Non | XXX |
| A5 | D5 : latence uniquement sur bare metal ; Docker uniquement pour débit/mémoire | Oui/Non | XXX |
| A6 | D6 : Windows-only en v1 ; hypothèse mobile gelée jusqu'à vérification de midir-Android | Oui/Non | XXX |

## Périmètre v1
| # | Décision | Recommandation | Approbation |
|---|---|---|---|
| A7 | D7 : labels en v1 ; partition en phase 2 | Oui/Non | XXX |
| A8 | D8 : clavier lumineux en phase 2 (surbrillance à l'écran en v1) | Oui/Non | XXX |
| A9 | D9 : 1 SF2 embarqué (+vérifier la licence du SF2) ; soundfonts utilisateur en phase 2 | Oui/Non | XXX |
| A10 | D11 : 3 métriques (rythme, mélodie, total) | Oui/Non | XXX |
| A11 | D12 : pipe annulé ; contrat = 2 endpoints HTTP JSON | Oui/Non | XXX |
| A12 | D13 : timeBeginPeriod ON par défaut, A/B avant d'écarter | Oui/Non | XXX |

## Informations personnelles/stratégiques (XXX — vous seul pouvez répondre)
| # | Question | Pourquoi c'est important |
|---|---|---|
| XXX-1 | D14 : matériel de l'ordinateur portable de développement (CPU/RAM/audio) ? | Calibration des hypothèses D10 |
| XXX-2 | Intention réelle de commercialiser à l'horizon du projet ? | Si oui, rouvrir l'évaluation des licences (tarifs BASS, LGPL et usage commercial) |
| XXX-3 | Progression hors ligne en v1 : file append-only + sync (recommandé) ou en ligne uniquement (encore plus simple) ? | Persistance (X5/X6) |
| XXX-4 | Authentification des profils dans Laravel (comptes ?) ou profils locaux anonymes ? | Sécurité/périmètre M5 |
| XXX-5 | Fournisseur de CI hébergée de préférence ? | Pipeline (07) |
| XXX-6 | Acceptez-vous d'utiliser le soundfont FluidR3_GM après vérification de sa licence, ou indiquez-vous un autre SF2 ? | D9 |
| XXX-7 | Le jalon M2 peut-il dépendre de vous pour les tests physiques (disponibilité/participation) ? | Banc A |

## Ordre suggéré de résolution
A1 → A2 → A3 (avec vérification T5 si oxisynth est préféré) → A4–A6 → périmètre → XXX-1..7. Une fois A1–A6 approuvés, M0 peut démarrer lors d'un nouveau tour (EXEC).
— OpenCode — GLM-5.3 Flash
