> **Langue :** **Français** · [Português (BR)](../../pt-BR/benchmarks/m0-calibration.md) · [English (US)](../../en-US/benchmarks/m0-calibration.md) · [繁體中文](../../zh-TW/benchmarks/m0-calibration.md)

# Banc de calibration M0/R02 — Entrée MIDI physique et horloge

Statut : **Mesures bare metal exécutées le 07/12/2026 (AKAI MPK Mini Mk II connectée à l'hôte Windows ; résultats en section 5).**
Décision de référence : [`ADR 0005`](../../../.ai/adr/0005-midi-fisico-e-calibracao-m0-r02.md).

---

## 1. Spécifications matérielles vérifiées empiriquement (D14)

Collectées directement sur l'hôte (lecture seule, aucune valeur estimée) :

| Champ | Valeur vérifiée (`[OBS]`) |
| --- | --- |
| Modèle | `Dell Inc. Vostro 3520` |
| Processeur | `12th Gen Intel(R) Core(TM) i7-1255U` (10 cœurs / 12 threads) |
| Mémoire vive | `16 849 293 312` octets (`15.69 GiB` utilisables / `16 GB` physiques) |
| Système hôte (bare metal) | `Microsoft Windows 11 Pro 10.0.26300 (Build 26300)` |
| Audio intégré | `Cirrus Logic High Definition Audio` · `Intel Smart Sound (USB / Bluetooth)` |
| Contrôleur MIDI | `AKAI MPK Mini Mk II` (`USB\VID_09E8&PID_0045&MI_01`, driver Microsoft USB MIDI class-compliant) |

---

## 2. Distinction rigoureuse des métriques (Vérité avant tout)

1. **Jitter de réveil du timer (`--bench-timer`) :** dépassement (*overshoot*) mesuré par rapport au sommeil cible (ex. 1 000 µs) sur `MonotonicClock`. Mesure la granularité du planificateur du système d'exploitation, **et non** la latence MIDI.
2. **Intervalles inter-événements (`--capture`) :** espacement temporel entre deux événements MIDI consécutifs reçus. Reflète le jeu humain/contrôleur, **et non** la latence physique USB→application.
3. **Compteurs de file logicielle (`received_events`, `dropped_events`, `ignored_messages`) :** `dropped_events == 0` confirme l'absence de débordement de la file bornée en mémoire, **sans prouver** l'absence de pertes au niveau du pilote OS ou du matériel USB.
4. **Latence physique de bout en bout (MIDI→son, D10) :** sera mesurée en **M2/R06** une fois le moteur de synthèse audio branché.

---

## 3. Statut de D13 (`timeBeginPeriod` sous Windows)

Le workspace `engine/` impose `unsafe_code = "forbid"`. Aucune crate publique sûre, maintenue et permissivement licenciée n'encapsule `timeBeginPeriod`/`timeEndPeriod` sans FFI `unsafe` dédiée. Conformément aux directives du Maintainer, **l'interrupteur ON/OFF de `timeBeginPeriod` est consigné comme pendance documentée** (`ADR 0005`). L'outil `--bench-timer` mesure d'abord le jitter baseline natif de Windows 11 Build 26300 afin d'évaluer empiriquement si une dérogation FFI isolée sera jamais justifiée.

---

## 4. Procédure reproductible sur bare metal Windows

1. Télécharger l'artefact `rp-midi-probe-windows-x86_64` (`rp-midi-probe.exe`) produit par le job `Engine Physical MIDI (windows-latest)` du PR, ou compiler nativement sous Windows :
   ```powershell
   cd engine
   cargo build --release --bin rp-midi-probe --features physical-midi --locked
   ```
2. Connecter l'**AKAI MPK Mini Mk II** en USB sur l'hôte Windows bare metal.
3. Exécuter les trois commandes et coller les sorties exactes dans la section 5 ci-dessous :
   ```powershell
   .\rp-midi-probe.exe --list
   .\rp-midi-probe.exe --bench-timer --seconds 60 --sleep-us 1000
   .\rp-midi-probe.exe --capture "MPK Mini Mk II" --count 200
   ```

---

## 5. Résultats mesurés sur bare metal

Exécution du 07/12/2026, hôte Windows natif (le WSL n'a servi qu'à lancer le processus
Windows — aucun WSL/Docker dans le chemin de mesure), binaire de l'artefact CI
`rp-midi-probe-windows-x86_64` (run 47859666742, job `Engine Physical MIDI (windows-latest)`
= SUCCESS, commit `8cff0ee`) :
SHA-256 `dd820b914804f96a96798a990b5133e802c95d01875f5e9e3daa7c610d56c29a`.

### 5.1 Énumération MPK (`--list`)

| ID | Port Name |
| --- | --- |
| 0 | MPK Mini Mk II |

### 5.2 Jitter de l'horloge, 60 s (`--bench-timer --seconds 60 --sleep-us 1000`)

| Metric | Value |
| --- | --- |
| OS | `windows` (x86_64) |
| Duration (s) | 60 |
| Target sleep (us) | 1000 |
| Samples | 30483 |
| Mean overshoot (us) | 967.91 |
| Stddev (us) | 543.59 |
| Variance (us^2) | 295487.80 |
| Overshoot p50 / p95 / p99 / max (us) | 997 / 2094 / 2487 / 18449 |

Note (D13) : le toggle ON/OFF de `timeBeginPeriod` sous Windows reste une pendance
fondamentée (le workspace impose `unsafe_code = "forbid"`). Baseline sans le toggle :
overshoot de l'horloge monotone p99 = 2487 µs (2,5 ms), max 18,4 ms — donnée d'entrée
documentée pour les décisions d'ordonnancement M1/M3 ; une éventuelle exception FFI
exigerait son propre re-benchmark.

### 5.3 Capture physique de la MPK (`--capture 0 --count 200`), Maintainer jouant

| Metric | Value |
| --- | --- |
| Port | `0` (MPK Mini Mk II) |
| Captured events | 200 |
| Total span (ms) | 12277.34 |
| Queue received_events | 200 |
| Queue dropped_events | 0 |
| Ignored messages | 0 |
| Inter-event delta min / p50 / p95 / p99 / max (us) | 922 / 32758 / 202011 / 277240 / 414964 |

Conformément à la note du probe : les deltas inter-événements mesurent l'espacement
humain/contrôleur, **pas** la latence physique USB→application ; `dropped_events == 0`
confirme zéro perte dans la file logicielle, sans prouver l'absence de pertes côté
driver ou matériel.

### 5.4 Fenêtre de monitoring (45 s, `--monitor 0`), Maintainer jouant

| Metric | Value |
| --- | --- |
| Events observed | 112 |
| NoteOn / NoteOff | 56 / 56 (équilibrés) |
| Velocity min / p50 / max | 1 / 72 / 127 |
| Distinct notes | 25 |
| Queue drops / ignored | 0 / 0 |
| CC events in window | 0 (aucun CC64/wheel capturé dans cette fenêtre) |

### 5.5 Critères de sortie M0/R02 (roadmap GRILL 003)

- Mesures enregistrées dans `docs/{fr,pt-BR,en-US}/benchmarks/m0-calibration.md` : **atteint**.
- Zéro perte dans la file logicielle sous jeu physique : **atteint** (0 drops / 0 ignored
  sur les deux sessions).
- Intégrité NoteOn/NoteOff : **atteinte** (56/56 équilibrés ; compteurs `PianoState`
  cohérents).
- Baseline du timer (D13) mesurée : **atteinte** (§5.2) ; le toggle `timeBeginPeriod`
  reste une pendance fundamentée, en attente d'une abstraction sûre.
- Latence physique bout en bout : **explicitement hors périmètre** de M0/R02 (D10 — mesurée
  en M2/R06 avec le moteur de synthèse) ; aucune allégation e2e n'est faite ici.

### 5.6 Limites de la méthodologie

1. Une run de timer de 60 s et deux sessions physiques (capture de 200 événements +
   monitoring de 45 s) ; ce n'est pas une campagne statistique exhaustive sur plusieurs
   jours/profils de température.
2. La fenêtre de monitoring n'a pas inclus de mouvement CC/sustain ; le traitement de CC64
   reste validé uniquement par les tests unitaires dans cette rodada.
3. Les timestamps proviennent du `MonotonicClock` du processus, avec un polling de 500 µs
   (`POLL_INTERVAL`) ; la latence côté USB/driver n'est pas observable avec cet outil.
