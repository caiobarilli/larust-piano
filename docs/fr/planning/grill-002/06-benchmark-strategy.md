> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-002/06-benchmark-strategy.md) · [English (US)](../../../en-US/planning/grill-002/06-benchmark-strategy.md) · [繁體中文](../../../zh-TW/planning/grill-002/06-benchmark-strategy.md)

# GRILL 002 — Stratégie de benchmarks (D5, D10, D13)

Statut : plan ; aucun chiffre mesuré. Toutes les valeurs de D10 sont des HYPOTHÈSES DE BANC (M0).

## Banc A — bare metal Windows (latence e2e)
- Prérequis : **calibrer la latence propre du MPK** (événement sur le périphérique → horodatage dans l'application) et la soustraire de l'e2e avant d'évaluer l'application.
- Scénario 1 (M0) : paire de mesures avec `timeBeginPeriod` ON/OFF (60 s apparié, même charge) : jitter de réveil, jitter du callback MIDI, e2e p99. N'écarter le commutateur que si delta <10 % de la variance (D13 ; preuve C9).
- Scénario 2 (M2/M4) : MIDI-in réel (MPK, touche enfoncée par le Maintainer) → son : e2e nominal ≤10 ms, p99 ≤16 ms, plafond 20 ms (hypothèses) ; mesurer p50/p99 sur N≥1 000 événements.
- Scénario 3 (M3) : rendu dense (charge synthétique de notes ; cible : 60 fps avec p99 ≤14 ms par frame) — **critère d'élimination du rendu défini avant M3** (ex. : si egui ne tient pas la charge, remplacer la couche de peinture en conservant `rp-render`).
- Scénario 4 « pianiste le plus rapide » (M4+) : rampe 100→5 000 ev/s via loopback virtuel : 0 perte, file bornée, latence stable.
- Scénario 5 « orchestre virtuel » (M4+) : 16 canaux × 16→128 voix, soundfont fixe : CPU %, RSS, underruns (objectif binaire : 0 sur 10 min).

## Banc B — Docker 4/6 Go (débit/mémoire uniquement)
- Scénarios : catalogue/API Laravel sous charge (req/s, p50/p99, RSS), traitement de la file de faits, parsing/agrégation de 1 000+ événements en Rust côte à côte avec PHP (benchmark comparatif autorisé par la prémisse).
- Métriques : cgroup (RSS/limites), `cpu.stat` (throttling), compteurs internes de la file ; horloge monotone du processus.
- **Hors périmètre en Docker** : latence musicale e2e (l'audio null ne mesure pas ; timers de VM dégradés ~0,5–1 ms) et voix/synthèse audible.
- Piège RAM : PHP-FPM + Rust + données dans les mêmes 4/6 Go — mesurer chaque côté isolément avant l'ensemble.

## Benchmark PHP × Rust (autorisé par la prémisse)
- Domaine calcul : parsing+agrégation de 10 000 événements MIDI → statistiques (binaire Rust vs script PHP) : temps total, RSS.
- Domaine API : endpoint de catalogue (Laravel) vs endpoint équivalent en Rust (s'il existe) : req/s et p99 sous charge.
- **Interdiction** : comparer le GC de PHP aux garanties temps réel de Rust comme s'il s'agissait de la même métrique — le résultat documente uniquement la frontière par domaine de charge (ce n'est pas un classement de langages).

## Publication des résultats
- Chaque mesure est enregistrée dans `docs/planning/benchmarks/` avec la date, le matériel (D14 XXX), les versions complètes, et étiquetée ASPIRATION→MESURE.
