> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-001/05-performance.md) · [English (US)](../../../en-US/planning/grill-001/05-performance.md) · [繁體中文](../../../zh-TW/planning/grill-001/05-performance.md)

# GRILL 001 — Performance Engineer (propositions + révision post-critique)

Statut : proposition. TOUS les chiffres sont des cibles initiales issues de connaissances publiques, PAS des mesures.

## 1. Objectifs proposés (révisés après critique — T4)

| Métrique | Objectif proposé | Statut |
|---|---|---|
| MIDI-in → événement ordonnancé | p99 ≤ 1 ms | aspiration ; exige un banc bare-metal |
| MIDI-in → audio e2e | ≤ 10 ms idéal / ≤ 20 ms p99 | aspiration ; tampon 5–10 ms + frame 16,6 ms se disputent déjà le budget — à réconcilier avec Graphics (06) |
| Frame 60 fps | ≤ 16,6 ms ; p99 ≤ 14 ms | aspiration |
| Jitter d'horloge | ≤ 1 ms de dérive/min | aspiration |
| Voix simultanées | **64 (Perf) vs 128 (Audio) — DIVERGENCE ouverte** | aucune mesure ; le soundfont pèse plus que l'architecture |
| Rafale MIDI | ≥ 1 000 ev/s, file bornée, 0 perte | aspiration |
| Underruns | 0 sur une session de 10 min | objectif binaire |

*(Critique : « des objectifs sans banc de test sont de la prose » — adopté : aucune cible n'est contraignante avant le benchmark physique.)*

## 2. Benchmarks
- **Scénario A « pianiste le plus rapide »** : un générateur déterministe injecte une rampe 100→5 000 ev/s via MIDI loopback ; mesure la perte (in vs out), la latence p50/p99 (injection→callback), la croissance de la file.
- **Scénario B « orchestre virtuel »** : 16 canaux × 16→128 voix, soundfont fixe ; CPU %, RSS, underruns.
- **Docker 4/6 Go** (RÉVISÉ — T6) : valable UNIQUEMENT pour le débit et la mémoire (audio null, timers dégradés en VM ~0,5–1 ms sous WSL2). **Tout objectif de latence exige du bare metal Windows avec MIDI physique** — prérequis qu'aucun des 5 spécialistes n'avait inclus dans son plan ; ajouté par la critique.
- Métriques : RSS/cgroup, `cpu.stat`, compteurs internes de file/underrun ; horloge monotone du processus (jamais wall-time).
- Piège RAM : PHP-FPM + un gros soundfont ensemble peuvent dépasser 4–6 Go — mesurer chaque côté séparément.

## 3. PHP vs Rust (frontière honnête)
- **Rust** : boucle audio (aucune pause imprévisible > ~1 ms), ordonnancement MIDI, rendu 60 fps, synthèse/voix, hot path des notes. Critère : tout code devant GARANTIR un p99 sans pause de runtime.
- **PHP/Laravel** : catalogue, API web, comptes, CRUD, statistiques (C16) — latence humaine > 100 ms acceptable.
- **Limite** : PHP ne garantit pas un p99 soutenu < ~10 ms (GC + modèle de requête). **Interdiction de conception : le processus PHP n'appelle jamais le thread audio de manière synchrone** — uniquement une file de commandes idempotentes + événements agrégés en retour.

## 4. Concepts de Synthesia à reprendre (pas le code)
1. Cache de texte rastérisé (leçon étiquettes 10.9) ; 2. catalogue hors du frame path (10.8) ; 3. file lock-free SPSC pour les événements MIDI→audio (C10 : SRW/condvars/SList) ; 4. QPC monotone comme unique source de temps + `timeBeginPeriod` **jusqu'à preuve du contraire** (C9 atteste son usage dans Synthesia ; l'hypothèse de l'écarter a été rétrogradée par la critique T6 — mesurer d'abord) ; 5. dégradation gracieuse (C13).

## 5. Pièges
- GC de PHP dans la boucle audio : interdiction structurelle (frontière par processus+file).
- Le rendu n'attend jamais d'E/S (leçon 10.8) — chargements dans un threadpool.
- Aucune nouvelle allocation par événement/frame sur le hot path audio (pré-allocation des voix/messages).

## Questions au Maintainer
1. Backend audio cible sur l'hôte (WASAPI/ASIO ?) — définit l'objectif e2e.
2. Le benchmark Docker mesure-t-il la latence ? (la critique répond : non)
3. Acceptez-vous une frontière PHP↔Rust = processus séparé + file (coût IPC) ?
4. Matériel minimal cible ?
