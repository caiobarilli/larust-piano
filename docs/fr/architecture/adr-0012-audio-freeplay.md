> **Langue :** **Français** · [Português (BR)](../../pt-BR/architecture/adr-0012-audio-freeplay.md) · [English (US)](../../en-US/architecture/adr-0012-audio-freeplay.md) · [繁體中文](../../zh-TW/architecture/adr-0012-audio-freeplay.md)

# ADR 0012 — Robustesse du Moteur Audio Temps Réel et Expérience Freeplay (GRILL 005)

- **Référence canonique :** [`.ai/adr/0012-robustesse-moteur-audio-et-freeplay-grill-005.md`](../../../.ai/adr/0012-robustesse-moteur-audio-et-freeplay-grill-005.md)
- **Statut :** Approuvé (GRILL 005 — Décisions 1 à 6, exécution incrémentale sous autorisation individuelle)
- **Date :** 2026-12-08
- **Décideur :** Maintainer
- **Audit :** AGY (Gemini 4 Neon Medium) ; deux tours adversariaux avec **Fourier — L'Ingénieur du Son** et **Pascal — L'Architecte du Système** (`gemini-4-hydrogen-medium`)
- **ADRs antérieurs préservés :** [ADR 0003](../../../.ai/adr/0003-motor-musical-m0-r01.md), [ADR 0005](../../../.ai/adr/0005-midi-fisico-e-calibracao-m0-r02.md), [ADR 0006](../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md), [ADR 0007](../../../.ai/adr/0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md), [ADR 0008](../../../.ai/adr/0008-synth-engine-e-ring-spsc-m2-r05.md), [ADR 0011](../../../.ai/adr/0011-arquitetura-sintese-rustysynth-e-soundfonts-sf2.md).

---

## 1. Contexte et constats sur Windows natif

La première validation pratique sur **Windows natif** avec l'**AKAI MPK Mini** et **MuseScore General** (SHA-256 vérifié) a confirmé la production sonore, tout en révélant six problèmes : (1) latence perceptible, (2) volume perçu très faible, (3) sensibilité *velocity* insatisfaisante, (4) Freeplay ne s'ouvre pas sans périphérique MIDI connecté, (5) les touches virtuelles ne produisent pas de son à la souris, (6) retour visuel insuffisant sur l'intensité des notes.

Le banc de développement utilise l'**AKAI MPK Mini** ; le **Casio 88 touches** est réservé à la validation finale ; **Windows natif** sert de référence pour les mesures physiques de latence.

---

## 2. Faits prouvés, Hypothèses et Apports du GRILL 005

### 2.1 Faits prouvés dans le code et les dépendances figées

- **Chemin MIDI et WASAPI :**
  - `rp_freeplay.rs:117-131` effectue un polling `thread::sleep(500 µs)` après un `mpsc::sync_channel` (`midir_backend.rs:84-94`, `inbound.rs:115`).
  - `cpal 0.17.3` (`wasapi/device.rs:705-712, 1230-1235`, audit **Fourier** Tour 1, confirmé par **Pascal** Tour 2) initialise WASAPI en mode partagé v1 (`IAudioClient::Initialize`, `hnsPeriodicity = 0`), soumis au plancher `DefaultDevicePeriod` (~10 ms). `BufferSize::Fixed` ne baisse pas seul ce plancher.
  - `cpal 0.17.3` (`Cargo.toml:145-147, 214-216`, audit **Pascal** Tour 2) : `audio_thread_priority` introduit une dépendance historiquement `MPL-2.0`, hors liste blanche de `engine/deny.toml`.
- **Atténuation relative interne de `rustysynth 1.3.8` (audit Fourier Tour 1) :**
  - `master_volume = 0.5` (`-6,02 dB`), `channel_gain = (volume * expression)^2` (`-4,42 dB`), panoramique central `cos(π/4)` (`-3,01 dB`) : **`-13,45 dB` d'atténuation relative fixe** avant vélocité et SoundFont, plus **`-11,91 dB`** d'atténuation relative à `velocity = 64` via `(v/127)^2` (`voice.rs:141`). *Il s'agit d'atténuations relatives en dB, et non de niveaux absolus mesurés en dBFS.*
  - `NON_AUDIBLE = 1.0e-3` (`-60 dB`, `soundfont_math.rs:11`, `voice.rs:194`) coupe immédiatement les touches très douces (`v <= 4..8`).
  - Croisement **Fourier / Pascal** (Tour 2) : `BiQuadFilter` s'arrête à la fin de l'enveloppe (`voice.rs:202`) ; le risque de dénormaux persistants en silence concerne `AllPassFilter` du `Reverb` (`reverb.rs:328-391`).
- **Bugs et écarts architecturaux avérés (dossier + audit Pascal Tour 1) :**
  - Fermeture immédiate sans MIDI (`rp_freeplay.rs:283-286`) ; absence de hit-testing souris (`rp_freeplay.rs:465-537`) ; `ActiveNotes([bool; 128])` au lieu de `PianoState` (`keyboard.rs:212-236`, `rp_freeplay.rs:486, 525`).
  - Perte du `SpscConsumer` réel en fallback (`rp_freeplay.rs:220-243`) ; `SPSC_CAPACITY = 512` au lieu de `2048` (`rp_freeplay.rs:24`) ; `switch_midi_port` bloquant par `join()` sur UI sans `note_off_all` (`rp_freeplay.rs:388-407`) ; `EngineSwapSlots` appelant `try_lock` à chaque callback et `mpsc::try_send` en RT (`output.rs:206-266, 375-377`) ; troncature multicanal `frames > 4096` (`output.rs:388-403`) ; repeint inconditionnel à ~120 Hz (`rp_freeplay.rs:540`).

### 2.2 Hypothèses en attente de mesure empirique

1. Décomposition réelle de la latence e2e sur Windows natif (`midir -> SPSC -> WASAPI -> DAC`) et respect de `<= 10 ms` nominal / `p99 <= 20 ms` après suppression du `sleep(500 µs)`.
2. Niveaux absolus mesurés (Peak dBFS, dBTP, RMS, LUFS) de `MuseScore_General.sf2` et `FluidR3_GM.sf2`.
3. Histogramme réel des vélocités de l'AKAI MPK Mini (`N >= 100`), puis du Casio 88 touches en validation finale.
4. Ratio `CPU_silence / CPU_actif` sur 10 s de silence après note avec réverbération active.

### 2.3 Connaissances absorbées de `georgi/dsp-for-vibecoders`

Application sélective des règles de [`georgi/dsp-for-vibecoders`](https://github.com/georgi/dsp-for-vibecoders) : contrats et unités (`dB` vs `dBFS` vs `dBTP` vs `LUFS`, Chap. 1) ; discipline RT stricte, SPSC clavier virtuel et metering `AtomicU32` (Chap. 2) ; gain staging propre sans waveshaper naïf aliasé (Chap. 3, 4, 7) ; lissage `alpha = exp(-1/(tau*fs))` (Chap. 5) ; harnais *anti-Goodhart* et *tail latency* `p50/p99/p99.9/max` (Chap. 11, 12) ; sub-blocking des tampons surdimensionnés (Chap. 13) ; écoute contrôlée à volume égalisé (Chap. 14) ; séparation Zone 1 / Zone 2 (Chap. 15).

---

## 3. Décisions approuvées

1. **Séquence incrémentale (approbation individuelle requise avant chaque incrément) :**
   - **Incrément 1 :** Instrumentation et diagnostic baseline uniquement (zéro correction fonctionnelle P0).
   - **Incrément 2 :** Indépendance Freeplay, interaction souris, chemin MIDI direct (`midir` -> `SpscProducer`), second anneau SPSC + masque `[u8; 128]` anti-collision sur le même canal, retour visuel basé sur `PianoState`, repeint orienté événements et correction des bugs identifiés.
   - **Incrément 3 :** Gain staging (`MasterGain` lissé + metering), courbes de vélocité (`VelocityCurve`) et qualité sonore.
   - **Incrément 4 :** Validation physique Windows natif (AKAI MPK Mini puis Casio 88 touches) et évaluation des critères `ADR 0011`.
2. **`MasterGain` et limiteur :** `MasterGain` réglable et lissé avec mesure de pic et de clipping (`AtomicU32`). Limiteur uniquement sur preuves empiriques ; aucun lookahead sans preuve empirique et approbation expresse.
3. **`VelocityCurve` :** `Neutral` par défaut (identité stricte MIDI `0..=127`) ; profils configurables dont `Mini-Keys` ; tout plancher minimal (contre `NON_AUDIBLE`) doit être explicite et séparé de `Neutral`.
4. **Vélocité souris :** déterminée par la position verticale Y dans la touche (haut doux, bas fort), avec `NoteOff` garanti (glissando, sortie de fenêtre, perte de focus).
5. **Restrictions maintenues :** `ADR 0011` et `ADR 0006 DEC-09` intacts sur WASAPI, `IAudioClient3`, `timeBeginPeriod`, `audio_thread_priority`, `rustysynth`, `cpal`, `unsafe_code = "forbid"` et `engine/deny.toml`. M3/R07 non démarré.
6. **Réserves techniques obligatoires :**
   - Un `AtomicBool` *fast-path* dans `EngineSwapSlots` n'élimine pas totalement le mutex du chemin audio : ne pas déclarer ce chemin *lock-free* tant que `try_lock` existe dans le callback.
   - Distinguer strictement atténuation relative (`dB`) et niveau absolu (`dBFS`) ; ne jamais présenter une estimation comme une mesure.
   - Maintenir séparés faits prouvés, hypothèses et décisions.
