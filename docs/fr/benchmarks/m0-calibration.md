> **Langue :** **Français** · [Português (BR)](../../pt-BR/benchmarks/m0-calibration.md) · [English (US)](../../en-US/benchmarks/m0-calibration.md)

# Banc de calibration M0/R02 — Entrée MIDI physique et horloge

Statut : **Prêt pour exécution physique sur bare metal (mesures AKAI MPK Mini Mk II en attente d'intervention du Maintainer).**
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

- **Énumération MPK (`--list`) :** *EN ATTENTE D'EXÉCUTION PHYSIQUE*
- **Jitter timer 60 s (`--bench-timer`) :** *EN ATTENTE D'EXÉCUTION PHYSIQUE*
- **Capture physique MPK ≥ 200 événements (`--capture`) :** *EN ATTENTE D'EXÉCUTION PHYSIQUE*
