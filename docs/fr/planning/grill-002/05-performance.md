> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-002/05-performance.md) · [English (US)](../../../en-US/planning/grill-002/05-performance.md) · [繁體中文](../../../zh-TW/planning/grill-002/05-performance.md)

# GRILL 002 — Performance Engineer (affinage post-critique + nouvelles prémisses)

Statut : proposition. Aucun chiffre n'est opposable avant MESURE (banc de test). Prémisses : portfolio non commercial ; PHP séparé par processus (peut faire l'objet d'un benchmark) ; Docker 4–6 Go comme scénario candidat ; AKAI MPK Mk II réel disponible.

## 1. Décisions

| D# | Décision | Justification |
|---|---|---|
| D5 | Benchmark sur DEUX bancs : (a) bare metal Windows + MPK réel → latence/underruns/voix ; (b) Docker 4/6 Go → UNIQUEMENT débit/mémoire/charge (PHP-FPM+Rust côte à côte) | Critique T6 : les timers dégradés (~0,5–1 ms) et l'audio null en VM invalident la latence ; Synthesia utilise timeBeginPeriod (C9) → sensible à un timer réel |
| D10 | Budget e2e PAR SEGMENT (le rendu de frame est un thread parallèle, il ne concurrence pas) : MIDI-in→événement ≤1 ms + planification→synthèse ≤1 ms + buffer audio ≤8 ms = **e2e nominal ≤10 ms ; p99 ≤16 ms (1 frame) ; plafond absolu 20 ms** | GRILL 001 admettait buffer+frame en concurrence sur le même budget — corrigé ; ≥10 ms est perceptible par les musiciens (consensus sur la latence musicale) |
| D13 | timeBeginPeriod : protocole A/B AVANT d'écarter (voir §2.3) | Preuve C9 : Synthesia l'UTILISE ; l'écarter sans mesurer = parier contre la seule preuve |
| D14 | Frontière de benchmark : comparer par DOMAINE de charge, jamais GC↔temps réel | Voir §4 |

## 2. Benchmarks

**2.1 Banc (a) bare metal — latence (unique source d'objectifs temporels).** Déroulé :
1. **Calibrer l'instrument d'abord** : MPK→PC possède une latence USB propre (~1–3 ms typique) ; la mesurer avec un enregistreur/audio de réponse ou une ligne de base loopMIDI. Tout objectif e2e **soustrait** la latence du contrôleur (sinon l'application porte la faute).
2. **MIDI-in→événement** : MPK réel + callback horodaté (QPC au point d'entrée) ; p50/p99 sur 10 min de jeu spontané + générateur de rafales (humain + script injectant via loopback virtuel sur le second « port »).
3. **e2e audible** : un humain joue, mesure par splitter audio matériel (Sortie→entrée de capture) OU méthode à deux horodatages (événement→callback du synthétiseur→compteur d'underruns) ; sessions de 10 min ; relevé des underruns.
4. **Scénario B voix** : 16 canaux × 16→128 voix, soundfont fixe ; CPU %, RSS, underruns → tranche la DIVERGENCE 64 vs 128 avec des chiffres.
5. **Participation humaine obligatoire** : 3 sessions d'environ 10 min (propriétaire du MPK) + ressenti subjectif consigné (note avant/après le temps audio). Sans humain, pas d'objectif « jouable ».
6. **timeBeginPeriod A/B (D13)** : même binaire, 2 exécutions de 60 s, ON vs OFF ; métriques = jitter de réveil planifié (Sleep/await de 1 ms, histogramme), jitter du callback MIDI-in, e2e p99. Règle : n'écarter que si le delta p99 < bruit de la variance propre (<10 % relatif). Note Win10 2004+ : le comportement des timers par processus a changé — mesurer sur le Windows cible réel.

**2.2 Banc (b) Docker 4/6 Go — débit/mémoire/charge (JAMAIS de latence).**
Scénarios pertinents : **catalogue/API** (req/s, p50/p99 HTTP — la latence de requête est une mesure de charge, pas du temps réel), **file d'événements** (ev/s soutenu, RSS, pertes), **mémoire** (RSS/cgroup de PHP-FPM vs processus Rust côte à côte). **Pourquoi PAS audio/latence** : aucun périphérique audio réel dans le conteneur (audio null = ne mesure pas l'e2e), le timer de VM dégrade la résolution (~0,5–1 ms) et l'ordonnancement vCPU introduit des pauses imprévisibles — y mesurer le p99 validerait un chiffre faux. L'audio null ne sert qu'au débit d'événements et aux compteurs internes.

## 3. PHP vs Rust (protocole équitable, autorisé par les prémisses)
- **Tâche 1 (calcul)** : parsing de 1 000 événements MIDI + agrégation de statistiques (comptages par canal/note). Rust (criterion) vs script PHP 8 ; mesurer temps total et RSS. Équitable : même fichier d'entrée, même résultat.
- **Tâche 2 (API de catalogue)** : même endpoint (liste de morceaux), PHP-FPM+opcache vs binaire Rust ; N req/s croissant (wrk/hey), mesurer p50/p99 et RSS.
- **NE PAS comparer** : les pauses de GC de PHP face aux garanties temps réel de Rust (domaines distincts) ; le cold start d'un framework face au hot path audio ; ni utiliser le résultat pour déplacer le hot path vers PHP — le résultat documente uniquement pourquoi la frontière passe par processus+file (05 GRILL 001 §3, maintenue).

## 4. Objectifs révisés (tableau unique — tous ASPIRATION jusqu'à exécution du banc (a))

| Métrique | Objectif | Statut | Source/justification |
|---|---|---|---|
| MIDI-in→événement planifié | p99 ≤1 ms | ASPIRATION | typique d'un pipeline WinMM+USB ; dépend de l'A/B de D13 |
| e2e MIDI→audio | ≤10 ms nominal ; **p99 ≤16 ms ; plafond 20 ms** | ASPIRATION | budget par segment (D10) ; 8 ms buffer + ~2 ms pipeline |
| Frame 60 fps | ≤16,6 ms, p99 frame ≤14 ms | ASPIRATION | définition de 60 fps ; thread parallèle |
| Jitter d'horloge (QPC) | ≤1 ms dérive/min | ASPIRATION | maintien de l'héritage GRILL 001 ; valider avec Clock factice |
| Voix simultanées | v1 = 64 ; mesurer 128 au Scénario B | ASPIRATION→MESURE | le soundfont pèse plus que l'architecture ; 64 est le plancher conservateur |
| Rafale MIDI | ≥1 000 ev/s, file bornée, 0 perte | ASPIRATION | générateur déterministe (loopback) |
| Underruns | 0 sur une session de 10 min | ASPIRATION (binaire) | banc (a) avec MPK |
| Débit catalogue/API (Docker) | MESURE, sans objectif préalable | MESURE en attente | rapporte un chiffre, ne valide pas un objectif |

## 5. Tests (résumé)
- **Unitaires** : trait Clock + Clock factice (temps déterministe, sans Sleep réel) ; evaluator avec cas MIDI fixes — y compris pédale CC64 avec état (critique A5 : notes maintenues ≠ simultanées) ; property test de file SPSC (0 perte, ordre).
- **Intégration** : loopback MIDI virtuel (backend de test derrière le trait MidiBackend) ; sink audio null avec compteurs d'underruns.
- **Smoke offscreen** : rendu de frame avec renderer factice — tourne en CI.
- **CI** : unitaires + intégration virtuelle + smoke + benchmarks de calcul (Tâche 1) en option. **Machine du Maintainer uniquement** : tout ce qui implique le MPK physique, l'A/B de D13, le Scénario B de voix, les benchmarks Docker 4/6 Go. JAMAIS de MIDI physique en CI.

## 6. Risques
1. La latence propre du MPK contamine l'e2e → calibrer l'instrument avant (§2.1.1) sinon les objectifs paraîtront systématiquement pires que la réalité.
2. L'A/B de D13 exige des sessions appariées (même machine, même charge de fond) — une exécution négligée produit du bruit et une fausse conclusion dans les deux sens.
3. PHP-FPM + gros soundfont ensemble peuvent dépasser 4–6 Go — mesurer les deux côtés séparément (hérité de T6/05).
4. La divergence 64/128 voix ne se tranche qu'une fois le Scénario B exécuté — ne pas conclure avant que le Maintainer fixe 64 par défaut.
5. L'objectif e2e ≤10 ms nominal dépend du buffer choisi (8 ms supposé) ; si l'audio exige un buffer plus grand sur le matériel du Maintainer, D10 est recalibré — la hiérarchie par segment survit, pas le chiffre.

## XXX (questions au Maintainer)
1. WASAPI ou ASIO comme cible sur l'hôte ? (détermine le buffer réel derrière le « ≤8 ms » de D10).
2. Acceptez-vous le protocole de calibration du MPK comme prérequis de la session de mesure ?
3. Confirmez-vous que le benchmark Docker ne couvre que catalogue/API/file (sans audio) et que le résultat PHP-vs-Rust documente la frontière, sans servir d'intrant à une refonte ?
