# Évaluation Comparative et Préparation de Validation — ADR 0012 Incrément 4

- **Date :** 2026-12-09
- **Branche :** `feat/adr-0012-inc4-validation-sf2-bench` (base `main @ 65ab4b5`, post-PR #41)
- **Statut :** **Incrément 4 en cours (volet headless/automatisé exécuté ; validation physique Windows + audition comparative + Casio 88 touches pendantes)**
- **Décisions Maintainer préservées :** limiteur maintenu désactivé ; SoundFont par défaut non modifié (`selected_default: null` dans `engine/assets/soundfonts/manifest.json`) jusqu'à approbation expresse du Maintainer.

---

## 1. Évaluation Comparative : `FluidR3_GM.sf2` vs `MuseScore_General.sf2`

| Critère | `FluidR3_GM.sf2` v3.1 (`74594e8f4250`) | `MuseScore_General.sf2` v0.2 (`ee51d2c4b152`) | Origine de la donnée |
| --- | --- | --- | --- |
| Licence SPDX | MIT | MIT | `engine/assets/soundfonts/manifest.json` |
| Taille sur disque | **141,52 MiB** (`148 398 306 B`) | **205,63 MiB** (`215 614 036 B`, +45,3 %) | `manifest.json` / mesuré |
| PCM en mémoire (`wave_data`) | **141,33 MiB** (`74 098 056` i16) | *Pendente (`--bench-inc4` Windows)* | Mesuré Debian (`--bench-inc4`) |
| Delta RSS processus (Linux) | **+143,0 MiB** (`VmHWM 145,4 MiB`) | *Pendente (Windows)* | Mesuré Debian (`--bench-inc4`) |
| Temps validation + SHA-256 + chargement | **187,61 ms** | *Pendente (`--bench-inc4` Windows)* | Mesuré Debian (`--bench-inc4`) |
| Presets / Instruments | 189 / 193 | 309 / 204 | `manifest.json` |
| Structure Preset `0:0` (C4) | `Yamaha Grand Piano` : 9 tranches `velRange` avec `initAtten` uniforme `14,00 dB` (`5,60 dB` effectif `rustysynth`) | *À inspecter via `--inspect-preset0`* (Steinway Model D multi-couches) | Mesuré Debian / Windows |
| C4 `vel=1, 4, 8` | Silêncio (`-inf`, `NON_AUDIBLE`) | Silêncio (`-inf`, `NON_AUDIBLE`) | Mesuré Debian & Windows |
| C4 `vel=64` (Gain 0 dB) | **`-28,27 dBFS`** / `-38,93 LUFS` | **`-33,75 dBFS`** (`-5,48 dB` vs FluidR3) | Mesuré Debian & Windows |
| C4 `vel=96` (Gain 0 dB) | **`-21,22 dBFS`** (`+3,17 dB` vs v=80) | **`-47,09 dBFS`** (inversion non monotonique) | Mesuré Debian & Windows |
| C4 `vel=127` (Gain 0 dB) | **`-16,36 dBFS`** / `-26,95 LUFS` | **`-20,80 dBFS`** (`-4,44 dB` vs FluidR3) | Mesuré Debian & Windows |
| Accord 10 notes + sustain `vel=64 / 100 / 127` | **`-17,80 / -10,25 / -6,07 dBFS`** | **`-24,91 / -28,91 / -7,97 dBFS`** | Mesuré Debian & Windows |
| Inversions non monotoniques (C4, 12 niveaux) | **`0`** | **>= 1** (`vel=96` ; aussi `vel=100` en accord) | Mesuré Debian & Windows |
| Headroom sans clipping (`MasterGain +6,0 dB`, accord 10 notes `vel=127`) | **`-0,07 dBFS` / `0` clips** | *Estimé ~`-1,97 dBFS` (à mesurer via `--eval-limiter`)* | Mesuré Debian (`--eval-limiter`) |
| Perf rendu continu (`N = 1 000` callbacks, 8 notes + sustain, 256f @ 48 kHz) | **mean `81,99 us`, p50 `78,29 us`, p99 `195,63 us`, max `377,68 us` (`1,54 %` budget), `0/1000` deadline misses** | *Pendente (`--bench-inc4` Windows)* | Mesuré Debian (`--release`) |
| Silence 10 s (Reverb ON) | **`0,414x`** (`15,67 us` moy., `0` NaN/Inf/subnormal) | **`0,082x`** (`15,48 us` moy., `0` NaN/Inf/subnormal) | Mesuré Debian & Windows |
| Qualité sonore perçue (audition musicale) | *Pendente d'audition du Maintainer sur Windows* | *Auditée partiellement en M2/R06 ; à comparer à volume égalisé avec `MasterGain`* | Maintainer (validation physique) |

### Synthèse objective et précautions méthodologiques (sans changer le défaut unilatéralement)
- **Réserve méthodologique obligatoire (environnements distincts) :** les mesures de `FluidR3_GM.sf2` proviennent de **Debian 13 (WSL2)** et celles de `MuseScore_General.sf2` de **Windows natif**. Il ne s'agit **pas** d'une comparaison contrôlée dans le même environnement ; une comparaison contrôlée exige l'exécution de `--bench-inc4` sur les deux SoundFonts sur la même machine Windows native.
- **Taille sur disque vs consommation RAM :** seule la taille sur disque est connue pour les deux fichiers (`141,52 MiB` pour `FluidR3_GM.sf2` vs `205,63 MiB` pour `MuseScore_General.sf2`). La consommation RAM/RSS de `MuseScore_General.sf2` n'est **pas extrapolée** et demeure pendante jusqu'à mesure équivalente.
- **Distribution des latences de rendu (`FluidR3_GM.sf2`, Debian WSL2, `N = 1 000`, 256f @ 48 kHz, budget `5 333,3 us`) :** distinction explicite entre moyenne (**`81,99 us`**, `1,54 %` du budget), médiane `p50` (**`78,29 us`**), queue `p99` (**`195,63 us`**), `p99.9` (**`305,29 us`**) et maximum observé (**`377,68 us`**, `7,08 %` du budget), avec `0/1000` deadline misses.
- **Autres faits mesurés (`FluidR3_GM.sf2` sous `rustysynth 1.3.8`) :** réponse dynamique monotone (`0` inversion sur C4), niveau naturel supérieur de `+4,4..+5,5 dB` sur les points mesurés, et marge sans clipping jusqu'à `MasterGain +6,0 dB` (`-0,07 dBFS` en accord dense `vel=127`).
- **Décisions Maintainer enregistrées :** SoundFont par défaut conservé ; limiteur maintenu désactivé ; `FluidR3_GM.sf2` préservé comme candidat ; audition comparative à volume égalisé (`MasterGain`) et validations physiques réservées à l'étape finale (aucun critère physique déclaré conclu).

---

## 2. Évaluation des Critères `ADR 0011` / `ADR 0012`

| Critère | Seuil `ADR 0011` / `ADR 0012` | État actuel |
| --- | --- | --- |
| Sécurité mémoire & allocations RT (`dhat`) | `0` allocation, `unsafe_code = "forbid"` | **VALIDÉ** (`0 blocks`, `0 B` sur pipeline complet Inc. 1–3) |
| Stabilité numérique & dénormaux (10 s silence, reverb ON) | `0` NaN/Inf/subnormal, ratio `< 1,20x` | **VALIDÉ** (`FluidR3_GM`: `0,414x` ; `MuseScore_General`: `0,082x` ; `0/0/0`) |
| Coût CPU rendu logiciel (`N = 1 000` callbacks, 256f @ 48 kHz) | `<< T_budget (5 333,3 us)`, `0` deadline miss | **VALIDÉ (headless Debian)** (`p99 = 195,63 us`, `1,54 %` CPU, `0/1000` misses) |
| Surcoût d'instrumentation (`AudioTelemetry`) | Négligeable | **VALIDÉ** (`116,7 ns/cb`, `0,00219 %` du budget) |
| Latence physique bare metal Windows (nominal / `p99`) | `<= 10 ms` nominal, `p99 <= 20 ms`, `0` underrun, `N >= 1 000` | **PENDANT** (bancada Windows natif : AKAI MPK Mini puis Casio 88 touches) |
| Audition comparative `FluidR3_GM` vs `MuseScore_General` | Décision Maintainer (`manifest.json`) | **PENDANT** (écoute sur Windows natif) |
| Validation finale Casio 88 touches (`VID_07CF/PID_6803`) | Clavier complet 88 touches + pédales + Freeplay | **PENDANT** (réservée à l'étape finale) |

---

## 3. Commandes Prêtes pour la Validation Finale Windows (Lorsque le Maintainer Souhaitera)

Depuis `engine/` sur Windows natif (`--release`) :

```powershell
# 1. Benchmark comparatif complet (mémoire, Preset 0:0, monotonicité, N=1000 callbacks, silence 10 s)
cargo run --release -p rp-synth --bin rp-audio-baseline --features rustysynth --locked -- --bench-inc4 "<chemin>\MuseScore_General.sf2" --callbacks 1000
cargo run --release -p rp-synth --bin rp-audio-baseline --features rustysynth --locked -- --bench-inc4 "<chemin>\FluidR3_GM.sf2" --callbacks 1000

# 2. Évaluation headroom/clipping MasterGain (+0..+18 dB) sur MuseScore_General
cargo run --release -p rp-synth --bin rp-audio-baseline --features rustysynth --locked -- --eval-limiter "<chemin>\MuseScore_General.sf2"

# 3. Latence live WASAPI + buffers effectifs + underruns
cargo run --release -p rp-synth --bin rp-audio-baseline --features rustysynth,audio-output --locked -- --live-audio --seconds 15 --sf2 "<chemin>\FluidR3_GM.sf2"

# 4. Audition Freeplay + télémetrie (fermer la fenêtre par X / Alt+F4, PAS Ctrl+C)
cargo run --release -p rp-render --bin rp-freeplay --features midi --locked -- --soundfont "<chemin>\FluidR3_GM.sf2" --diag-baseline
cargo run --release -p rp-render --bin rp-freeplay --features midi --locked -- --soundfont "<chemin>\MuseScore_General.sf2" --diag-baseline
```
