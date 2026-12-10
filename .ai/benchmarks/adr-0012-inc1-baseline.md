# Baseline Opérationnelle — ADR 0012 Incrément 1 (Instrumentation et Diagnostic)

- **Date :** 2026-12-09 (consolidée après exécution Windows du Maintainer sur PR #38)
- **Branches :** `feat/adr-0012-inc1-audio-baseline` (PR #38 mergeado) -> clôture consolidée dans `feat/adr-0012-inc2-freeplay-audio`
- **Environnements mesurés :** Debian GNU/Linux 13 (WSL2, `x86_64`) et Windows natif (`--release`, sortie audio `LG IPS FULLHD`, 48 kHz, stéréo), Rust `1.100.1` (`unsafe_code = "forbid"`, zéro nouvelle dépendance).
- **Statut global :** **Incrément 1 clôturé par autorisation du Maintainer** pour transition vers l'Incrément 2 ; mesures headless des deux SoundFonts (`FluidR3_GM.sf2` et `MuseScore_General.sf2`) complètes ; mesures physiques temps réel non collectées (`--live-audio`, `--diag-baseline` sans `Ctrl+C`, histogramme vélocité AKAI MPK Mini) **explicitement conservées comme pendantes** (aucune valeur inventée ; Casio 88 touches maintenu hors tension jusqu'à la validation finale).

## 1. Méthodologie

- **Latence interne vs physique (`ADR 0005` D10 / `ADR 0012`) :**
  - `AudioTelemetry` ([`telemetry.rs`](../../engine/crates/rp-synth/src/telemetry.rs)) utilise un `MonotonicClock` partagé entre le producteur MIDI et le callback audio (`render_stereo_callback_instrumented`).
  - `midi_to_audio_us` mesure exclusivement la **latence logicielle interne** (capture MIDI -> SPSC -> consommation au début du callback audio). Elle n'inclut pas le transport USB-MIDI, le mixeur/tampon WASAPI ni le DAC.
  - Histogramme atomique wait-free (857 tranches en `AtomicU64`, `0` allocation, `0` verrou, `0` I/O sur le thread RT), capturant `p50`, `p99`, `p99.9`, `max`, taille effective des tampons (`min/avg/max/last`), `deadline_misses` (`dur > T_budget`), `interval_overruns` (`dt > 1.5 * T_budget`), descartes SPSC et `cpal::StreamError::BufferUnderrun`.
- **Volume et gain staging ([`analysis.rs`](../../engine/crates/rp-synth/src/analysis.rs)) :**
  - **Peak (dBFS) :** `20 * log10(max(|L|, |R|))`.
  - **True Peak (dBTP) :** suréchantillonnage 4x par filtre FIR polyphase sinc fenêtré Blackman (48 coefficients, 12/phase, gain DC unitaire par phase, méthodologie ITU-R BS.1770-4 Annexe 2).
  - **RMS (dBFS) :** `20 * log10(sqrt(sum(L^2 + R^2) / (2 * N)))`.
  - **LUFS :** pondération K ITU-R BS.1770-4 (pré-filtre high-shelf +4 dB + passe-haut RLB), fenêtres 400 ms (recouvrement 75 %, pas 100 ms), portes absolue (-70 LUFS) et relative (-10 LU) pour LUFS Intégré + maximum momentané (400 ms).
  - Aucune modification de gain, de synthèse, de `rustysynth` ni de `cpal`.
- **Vélocité brute ([`velocity_profile.rs`](../../engine/crates/rp-midi/src/velocity_profile.rs)) :**
  - Capture directe des messages `NoteOn` (`velocity > 0`), sans courbe ni remappage ; `min`, `max`, `p10`, `p50`, `p90`, moyenne et histogramme 16 tranches (`N >= 100` attaques par dynamique `pp`, `mf`, `ff`).
- **Robustesse temps réel / dénormaux :**
  - Accord 8 notes avec sustain + réverbération active (1 s) -> relâchement (1 s) -> **10 s de silence prolongé** par blocs de 256 frames @ 48 kHz ; comptage exact `NaN`, `Inf`, `f32::is_subnormal()` et ratio `CPU_silence / CPU_active` (seuil `ADR 0012` : `< 1.20x`).

## 2. Résultats Headless Mesurés sur Debian (`--release`)

### 2.1 Coût de l'instrumentation (`--bench-overhead --iterations 100000`)

| Benchmark | Sans instrumentation (ns/cb) | Avec `AudioTelemetry` (ns/cb) | Surcoût (ns/cb) | % du budget 256f @ 48 kHz (5,33 ms) |
| --- | ---: | ---: | ---: | ---: |
| `NullSynth` (100 000 callbacks) | 17,3 | 134,0 | **116,7** | **0,00219 %** |
| `RustySynthEngine` synthétique 1 note (10 000 callbacks) | 20 277,5 | 19 057,1 | -1 220,4 (bruit < 6 %) | 0,00000 % |

### 2.2 Pipeline logiciel interne `MIDI -> SPSC -> callback` (`--bench-spsc --events 10000 --block-frames 256`)

| Métrique | Valeur mesurée (headless Debian) |
| --- | --- |
| Format / tampon effectif | 48 000 Hz, 2 ch ; 256 frames fixes (`T_budget = 5 333,3 us`) |
| Durée callback `p50 / p99 / p99.9 / max` | `164 / 435 / 1 945 / 9 936 us` |
| Latence interne `MIDI -> SPSC -> Audio` `p50 / p99 / p99.9 / max` (`N = 10 000`) | `0 / 1 / 2 / 12 us` |
| Descartes SPSC / `lost` / `recoveries` | `0 / 0 / 0` |
| `deadline_misses` (jitter WSL2 sans priorité RT) | `5` sur `10 000` (max `9 936 us`) |
| `backend_underruns` (headless, pas de périphérique WASAPI) | `0` (non applicable en headless) |

### 2.3 Gain Staging — `FluidR3_GM.sf2` (SHA-256 `74594e8f4250...` vérifié, 48 000 Hz)

| Scénario | Peak (dBFS) | True Peak (dBTP) | RMS (dBFS) | LUFS Int | LUFS Mom Max | Clips | TP Clips | NaN / Inf / Sub |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| C4 isolé `vel=1, 4, 8` | `-inf` | `-inf` | `-inf` | `-inf` | `-inf` | 0 | 0 | 0 / 0 / 0 |
| C4 isolé `vel=16` | `-52,35` | `-52,31` | `-68,13` | `-63,81` | `-60,22` | 0 | 0 | 0 / 0 / 0 |
| C4 isolé `vel=32` | `-40,31` | `-40,27` | `-56,09` | `-52,83` | `-48,19` | 0 | 0 | 0 / 0 / 0 |
| C4 isolé `vel=64` | `-28,27` | `-28,23` | `-44,05` | `-40,79` | `-36,15` | 0 | 0 | 0 / 0 / 0 |
| C4 isolé `vel=96` | `-21,22` | `-21,19` | `-36,99` | `-33,97` | `-29,20` | 0 | 0 | 0 / 0 / 0 |
| C4 isolé `vel=127` | `-16,36` | `-16,33` | `-32,14` | `-29,12` | `-24,34` | 0 | 0 | 0 / 0 / 0 |
| A4 isolé `vel=64` | `-28,44` | `-28,44` | `-45,55` | `-42,70` | `-36,91` | 0 | 0 | 0 / 0 / 0 |
| A4 isolé `vel=127` | `-16,54` | `-16,54` | `-34,02` | `-31,10` | `-25,45` | 0 | 0 | 0 / 0 / 0 |
| Accord dense 10 notes + sustain `vel=64` | `-17,80` | `-17,80` | `-36,73` | `-33,92` | `-27,23` | 0 | 0 | 0 / 0 / 0 |
| Accord dense 10 notes + sustain `vel=100` | `-10,25` | `-10,25` | `-28,82` | `-25,96` | `-19,33` | 0 | 0 | 0 / 0 / 0 |
| Accord dense 10 notes + sustain `vel=127` | `-6,07` | `-6,07` | `-24,66` | `-21,81` | `-15,18` | 0 | 0 | 0 / 0 / 0 |
| Stress 3x accord 10 notes + sustain (30 voix) `vel=127` | `-3,05` | `-3,05` | `-19,00` | `-16,44` | `-13,70` | 0 | 0 | 0 / 0 / 0 |

**Observations clés (`FluidR3_GM.sf2`) :**
- Coupure totale pour `vel <= 8` (`-inf dBFS`), confirmant empiriquement le seuil `NON_AUDIBLE = 1e-3` de `rustysynth 1.3.8`.
- À `vel=64` (jeu normal), une note isolée plafonne à `-28,27 dBFS` / `-40,79 LUFS` (très faible à l'écoute), tandis que même 30 voix simultanées à `vel=127` restent à `-3,05 dBFS` avec `0` clipping.

### 2.4 Gain Staging — `MuseScore_General.sf2` (Windows natif, `--release`, 48 000 Hz)

| Scénario | Peak mesuré (dBFS) | Clips / NaN / Inf / Subnormals | Écart vs `FluidR3_GM.sf2` |
| --- | ---: | ---: | ---: |
| C4 isolé `vel=1, 4, 8` | Silêncio (`-inf`) | `0 / 0 / 0 / 0` | Identique (`NON_AUDIBLE`) |
| C4 isolé `vel=16` | `-57,83` | `0 / 0 / 0 / 0` | `-5,48 dB` |
| C4 isolé `vel=32` | `-45,79` | `0 / 0 / 0 / 0` | `-5,48 dB` |
| C4 isolé `vel=64` | `-33,75` | `0 / 0 / 0 / 0` | `-5,48 dB` |
| **C4 isolé `vel=96`** | **`-47,09` (non monotonique)** | `0 / 0 / 0 / 0` | **`-25,87 dB`** |
| C4 isolé `vel=112` | `-22,98` | `0 / 0 / 0 / 0` | `-4,43 dB` |
| C4 isolé `vel=127` | `-20,80` | `0 / 0 / 0 / 0` | `-4,44 dB` |
| Acorde 10 notas + sustain `vel=64` | `-24,91` | `0 / 0 / 0 / 0` | `-7,11 dB` |
| **Acorde 10 notas + sustain `vel=100`** | **`-28,91` (non monotonique)** | `0 / 0 / 0 / 0` | **`-18,66 dB`** |
| Acorde 10 notas + sustain `vel=127` | `-7,97` | `0 / 0 / 0 / 0` | `-1,90 dB` |

**Analyse (`MuseScore_General.sf2` × `rustysynth 1.3.8`) :**
- *Fait prouvé dans le code :* `rustysynth 1.3.8` écarte intégralement les modulateurs SF2 `pmod`/`imod` (`soundfont_parameters.rs:58,62`) et applique une courbe fixe `(vel/127)^2` + `0.4 * initial_attenuation` (`voice.rs:139-146`).
- *Fait mesuré :* `MuseScore_General.sf2` présente un creux non monotonique d'environ `-20 dB` en `vel=96` (C4) et `vel=100` (accord 10 notes), alors que `FluidR3_GM.sf2` demeure monotonique.
- *Hypothèse (lien causal spécifique encore non prouvé) :* ce creux pourrait résulter de l'absence de `pmod`/`imod`, de différences d'`initialAttenuation`/niveau d'échantillon entre couches de vélocité du Preset `0:0`, ou de leur combinaison — à vérifier par `rp-audio-baseline --inspect-preset0`.
- **Observations pratiques Windows (Maintainer, sortie `LG IPS FULLHD`, 48 kHz stéréo) :** Freeplay produit du son mais volume très faible et latence perceptible ; le potentiomètre **K7** de l'AKAI MPK Mini agit sur le volume perçu (**hypothèse** : envoi probable de MIDI `CC 7` traité par `rustysynth` `synthesizer.rs:151`, à confirmer par capture du message MIDI effectivement reçu) ; l'irrégularité physique entre touches de l'AKAI MPK Mini relève du contrôleur matériel et n'est pas attribuée à un défaut du moteur.

### 2.5 Silence prolongé 10 s et dénormaux (Reverb ON, 256 frames @ 48 kHz, budget 5 333,3 us)

| SoundFont (plateforme) | `CPU_active` mean / max (us) | `CPU_silence` mean / p99 / max (us) | Ratio `silence/active` | `NaN / Inf / Subnormals` |
| --- | ---: | ---: | ---: | ---: |
| `MuseScore_General.sf2` (Windows natif) | `— / 10 641,40` | `15,48 / — / —` | **`0,082x`** (< 1,20x) | `0 / 0 / 0` |
| `FluidR3_GM.sf2` (Debian WSL2) | `108,89 / 10 082,05` | `17,78 / 28,39 / 52,42` | **`0,163x`** (< 1,20x) | `0 / 0 / 0` |
| `SyntheticTestSF2` (Debian WSL2) | `24,85 / 55,08` | `17,19 / 25,23 / 98,21` | **`0,692x`** (< 1,20x) | `0 / 0 / 0` |

### 2.6 Preuve de sécurité temps réel (`dhat`)

- `cargo test -p rp-synth --features rustysynth --test rt_zero_alloc --locked -- --nocapture` :
  - **0 allocation (`0 blocks`, `0 B`)** sur le chemin RT incluant `render_stereo_callback_instrumented`, `AudioTelemetry`, `EngineSwapSlots::try_swap_on_rt`, `pump_with_programs`, `recover_all` et `RustySynthEngine::render`.

## 3. Commandes de Validation Physique sur Windows Natif (Maintainer)

À exécuter depuis `engine/` sur Windows natif avec l'**AKAI MPK Mini** connecté (le **Casio 88 touches** reste réservé à la validation finale) :

```powershell
# 1. Profil gain staging + silence 10 s sur MuseScore_General.sf2 (et optionnellement FluidR3_GM.sf2)
cargo run --release -p rp-synth --bin rp-audio-baseline --features rustysynth --locked -- --sf2 "<chemin>\MuseScore_General.sf2"
cargo run --release -p rp-synth --bin rp-audio-baseline --features rustysynth --locked -- --sf2 "<chemin>\FluidR3_GM.sf2"

# 2. Tampons WASAPI effectifs, durée/intervalle callback, deadline misses et underruns (sans MIDI)
cargo run --release -p rp-synth --bin rp-audio-baseline --features rustysynth,audio-output --locked -- --live-audio --seconds 15 --sf2 "<chemin>\MuseScore_General.sf2"

# 3. Session Freeplay instrumentée (latence interne MIDI -> SPSC -> WASAPI + tampons + underruns à la fermeture)
cargo run --release -p rp-render --bin rp-freeplay --features midi --locked -- --midi-port "MPK" --soundfont "<chemin>\MuseScore_General.sf2" --diag-baseline

# 4. Profil de vélocité brute de l'AKAI MPK Mini (100 attaques pp, 100 mf, 100 ff, sans courbe)
cargo run --release -p rp-midi --bin rp-midi-probe --features physical-midi --locked -- --velocity-profile "MPK" --dynamic all --attacks 100
```

## 4. Limites et Mesures Physiques Encore Pendantes (Non Inventées)

- **Tampons WASAPI réels, durée/intervalle callback live et `backend_underruns` (`--live-audio`) :** non collectés à ce stade (pendants).
- **Latence interne live `MIDI -> SPSC -> WASAPI` (`rp-freeplay --diag-baseline`) :** interrompue par `Ctrl+C` avant exécution de `Drop` (rapport final non émis ; pendante — fermer par `X` / `Alt+F4` lors des prochaines mesures).
- **Histogramme de vélocité brute AKAI MPK Mini (`N >= 100` × `pp/mf/ff`) :** non collecté à ce stade (pendant).
- **Validation Casio 88 touches :** maintenu hors tension jusqu'à la validation finale (`Incrément 4`).
