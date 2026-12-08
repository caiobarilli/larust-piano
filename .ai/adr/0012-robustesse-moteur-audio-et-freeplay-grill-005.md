# ADR 0012 — Robustesse du Moteur Audio Temps Réel et Expérience Freeplay (GRILL 005)

- **Statut :** Approuvé (GRILL 005 — Décisions 1 à 6, sous gouvernance incrémentale)
- **Date :** 2026-12-08
- **Décideur :** Maintainer
- **Coordination et audit :** AGY (Gemini 4 Neon Medium) ; deux tours adversariaux avec **Fourier — L'Ingénieur du Son** et **Pascal — L'Architecte du Système** (`gemini-4-hydrogen-medium`)
- **Relations avec les ADRs antérieurs (préservés intégralement) :**
  - [ADR 0003](0003-motor-musical-m0-r01.md) : préserve `rp-core` pur/headless, `license = "MIT"` et `unsafe_code = "forbid"`.
  - [ADR 0005](0005-midi-fisico-e-calibracao-m0-r02.md) : préserve la discipline de calibration MIDI et la distinction latence interne vs latence physique (`D10`, `D13`).
  - [ADR 0006](0006-arquitetura-ui-sintese-e-persistencia-grill-003.md) : préserve `DEC-01` (`egui`/`eframe` + accessibilité), `DEC-02` (`rustysynth` derrière `SynthEngine`), `DEC-03` et `DEC-09` (pas de `timeBeginPeriod` sans preuve bare metal).
  - [ADR 0007](0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md) : maintient la portée v1 sans démarrer M3/R07 ni étendre vers WebAssembly ou mobile.
  - [ADR 0008](0008-synth-engine-e-ring-spsc-m2-r05.md) : préserve le contrat `SynthEngine`, l'anneau SPSC wait-free 100 % sûr (`DEFAULT_CAPACITY = 2048`) et la récupération déterministe (`D-R05.6`).
  - [ADR 0011](0011-arquitetura-sintese-rustysynth-e-soundfonts-sf2.md) : **historique préservé intégralement** ; maintient `rustysynth`, `cpal`, `engine/deny.toml`, les objectifs de latence bare metal Windows (`<= 10 ms` nominal, `p99 <= 20 ms`, `0` underrun, `N >= 100` calibration / `N >= 1 000` benchmark définitif) et la clause conditionnelle `IAudioClient3`.

## Contexte

Lors de la première validation pratique sur Windows natif avec l'**AKAI MPK Mini** et le SoundFont **MuseScore General** (SHA-256 vérifié), l'application Freeplay s'est ouverte et a produit du son, tout en exposant six défauts opérationnels :

1. Latence perceptible entre l'appui sur une touche et le son produit.
2. Volume audio perçu comme très faible.
3. Sensibilité du clavier (*velocity*) insatisfaisante.
4. Impossibilité d'ouvrir Freeplay sans périphérique MIDI connecté.
5. Absence de son lors du clic sur les touches virtuelles à la souris.
6. Retour visuel insuffisant sur l'intensité des touches appuyées.

Le GRILL 005 a confronté intégralement la base de code existante et les sources des dépendances figées (`rustysynth 1.3.8`, `cpal 0.17.3`) au manuel de référence [`georgi/dsp-for-vibecoders`](https://github.com/georgi/dsp-for-vibecoders), à travers un dossier technique suivi de deux tours adversariaux (Tour 1 indépendant, Tour 2 croisé) entre **Fourier** (DSP, synthèse, temps réel, latence, gain staging, dynamique) et **Pascal** (architecture Rust, concurrence, MIDI, UI, sécurité, robustesse).

L'**AKAI MPK Mini** reste le contrôleur de développement ; le **Casio 88 touches** est réservé à la validation finale ; **Windows natif** demeure la référence pour les mesures physiques de latence.

---

## Séparation stricte : Faits prouvés, Hypothèses et Contributions des deux tours

### Faits prouvés dans le code (traçabilité directe)

- **Latence MIDI et chemin d'événements :**
  - [`rp_freeplay.rs:117-131`](../../engine/crates/rp-render/src/bin/rp_freeplay.rs) : `MidiReaderHandle` interroge `MidirBackend` via `thread::sleep(Duration::from_micros(500))` après un `mpsc::sync_channel` intermédiaire ([`midir_backend.rs:84-94`](../../engine/crates/rp-midi/src/midir_backend.rs), [`inbound.rs:115`](../../engine/crates/rp-midi/src/inbound.rs)). Sans `timeBeginPeriod` (`ADR 0006 DEC-09`), la granularité du minuteur système Windows par défaut (~15,625 ms) peut amplifier cet appel `sleep`.
  - [`output.rs:31-35, 330-336`](../../engine/crates/rp-synth/src/output.rs) + `cpal 0.17.3` (`wasapi/device.rs:705-712, 1230-1235`, audité par **Fourier** au Tour 1 et confirmé par **Pascal** au Tour 2) : `cpal` initialise WASAPI en mode partagé v1 via `IAudioClient::Initialize(AUDCLNT_SHAREMODE_SHARED, ..., buffer_duration, 0, ...)`, avec `hnsPeriodicity = 0` (plancher lié au `DefaultDevicePeriod` du moteur audio Windows, typiquement ~10 ms). `BufferSize::Fixed` ne réduit pas à lui seul cette périodicité en deçà du plancher WASAPI v1.
  - `cpal 0.17.3` (`Cargo.toml:145-147, 214-216`, audité par **Pascal** au Tour 2) : la feature optionnelle `audio_thread_priority` dépend de `audio_thread_priority = "0.34"` (historiquement `MPL-2.0`, hors liste blanche de [`engine/deny.toml`](../../engine/deny.toml)).
- **Atténuation relative interne et dynamique dans `rustysynth 1.3.8` (audité par Fourier au Tour 1) :**
  - `synthesizer.rs:100` : `master_volume = 0.5_f32` (`-6,02 dB` d'atténuation relative).
  - `channel.rs:68, 211` + `voice.rs:242-243` : `channel_gain = (volume * expression)^2 = 0.6010` (`-4,42 dB` d'atténuation relative).
  - `voice.rs:251-262` : panoramique central `cos(π/4) = 0.7071` (`-3,01 dB` d'atténuation relative).
  - Total d'atténuation relative fixe de la chaîne avant vélocité et SoundFont : **`-13,45 dB`** (et **`-11,91 dB`** d'atténuation relative supplémentaire à `velocity = 64` via `(v/127)^2` dans `voice.rs:141`). *Distinction obligatoire :* il s'agit d'**atténuations relatives en dB**, et non de mesures de niveau absolu en **dBFS** (le niveau absolu de sortie dépend de l'amplitude des échantillons et de `initial_attenuation` du SoundFont et reste à mesurer).
  - `soundfont_math.rs:11`, `voice.rs:194` : `NON_AUDIBLE = 1.0e-3_f32` (`-60 dB`), coupant immédiatement les voix très douces (`v <= 4..8` selon le SF2).
  - `voice.rs:202` + `reverb.rs:294, 328-391` (affinage croisé **Fourier** / **Pascal** au Tour 2) : `BiQuadFilter` cesse d'être traité dès la fin de l'enveloppe de volume ; le risque persistant de dénormaux en silence se concentre sur `AllPassFilter` du `Reverb` (`CombFilter` disposant déjà d'un flush logiciel).
- **Défauts fonctionnels et architecturaux avérés (dossier + audit de Pascal au Tour 1) :**
  - [`rp_freeplay.rs:283-286`](../../engine/crates/rp-render/src/bin/rp_freeplay.rs) : sortie immédiate si `ports.is_empty()` (cause racine du blocage sans MIDI).
  - [`rp_freeplay.rs:465-537`](../../engine/crates/rp-render/src/bin/rp_freeplay.rs) : rendu uniquement via `painter`, sans détection de pointeur ni émission d'événements souris ; `SpscProducer` captif de `MidiReaderHandle`.
  - [`keyboard.rs:212-236`](../../engine/crates/rp-render/src/keyboard.rs) + [`rp_freeplay.rs:486, 525`](../../engine/crates/rp-render/src/bin/rp_freeplay.rs) : `ActiveNotes([bool; 128])` écarte la vélocité et les pédales, alors que [`PianoState`](../../engine/crates/rp-core/src/state.rs) les maintient déjà (`ADR 0011` point 5).
  - [`rp_freeplay.rs:220-243`](../../engine/crates/rp-render/src/bin/rp_freeplay.rs) : en cas d'échec de `CpalAudioOutput::open_default`, le `SpscConsumer` réel est perdu et remplacé par un anneau de secours immédiatement marqué `closed = true`.
  - [`rp_freeplay.rs:24`](../../engine/crates/rp-render/src/bin/rp_freeplay.rs) : `SPSC_CAPACITY = 512` diverge de `DEFAULT_CAPACITY = 2048` ([`spsc.rs:24`](../../engine/crates/rp-midi/src/spsc.rs), `ADR 0008`).
  - [`rp_freeplay.rs:388-407`](../../engine/crates/rp-render/src/bin/rp_freeplay.rs) : `switch_midi_port` exécute `join()` de manière synchrone sur le thread UI sans envoyer `note_off_all` au synthétiseur.
  - [`output.rs:206-266, 375-377`](../../engine/crates/rp-synth/src/output.rs) : `EngineSwapSlots::try_swap_on_rt` appelle `Mutex::try_lock()` à chaque callback RT et `mpsc::SyncSender::try_send(())` sur le thread RT.
  - [`output.rs:388-403`](../../engine/crates/rp-synth/src/output.rs) : troncature silencieuse `frames.min(max_frames)` lorsque `device_channels != 2` et `frames > 4096`.
  - [`rp_freeplay.rs:540`](../../engine/crates/rp-render/src/bin/rp_freeplay.rs) : `ctx.request_repaint_after(Duration::from_millis(8))` force un rendu `wgpu` continu à ~120 Hz même au repos.

### Hypothèses en attente de mesure empirique (non traitées comme faits)

1. Part exacte de chaque maillon dans la latence physique e2e sur Windows (`midir` -> SPSC -> callback WASAPI -> DAC) et capacité de `cpal` WASAPI v1 (après retrait du `sleep(500 µs)`) à respecter `<= 10 ms` nominal / `p99 <= 20 ms`.
2. Niveaux absolus mesurés (Peak dBFS, True Peak dBTP, RMS, LUFS) de `MuseScore_General.sf2` et `FluidR3_GM.sf2` sur note isolée et accord dense de 10 notes avec sustain.
3. Histogramme réel des vélocités émises par l'AKAI MPK Mini (`N >= 100` attaques *pp/mf/ff*), puis par le Casio 88 touches lors de la validation finale.
4. Impact réel des dénormaux en silence prolongé (10 s après note avec réverbération active : ratio `CPU_silence / CPU_actif < 1.2x`).

### Connaissances absorbées de `dsp-for-vibecoders`

- **Chap. 1 (Rule #1) :** contrats mathématiques explicites ; séparation stricte entre dB relatif, dBFS, dBTP (True Peak) et LUFS.
- **Chap. 2 (Rule #2) :** 0 allocation, 0 blocage, 0 syscall sur le thread RT ; clavier virtuel sur anneau SPSC dédié ; metering audio->UI par atomiques (`AtomicU32`) ; vigilance sur les dénormaux.
- **Chap. 3, 4 et 7 (Rules #3, #4, #7) :** gain staging transparent sans plafond arbitraire ; refus des waveshapers naïfs non anti-aliasés sur piano acoustique ; détection stéréo liée (`max(|L|, |R|)`) si un limiteur s'avère nécessaire.
- **Chap. 5 (Rule #5) :** lissage par échantillon de tout gain continu (`alpha = exp(-1 / (tau * fs))`) pour éliminer le *zipper noise*.
- **Chap. 11 et 12 (Rules #11, #12) :** harnais *anti-Goodhart* (blocs premiers `1, 3, 7, 13, 37, 113, 257, 512` sur les nouveaux modules DSP, courbes de transfert, détecteur de clics/slew-rate, chaos de silence 10 s) et mesure de *tail latency* (`p50/p99/p99.9/max` face à `T_budget = B / fs`).
- **Chap. 13, 14 et 15 (Rules #13, #14, #15) :** sub-blocking obligatoire des tampons surdimensionnés (`output.rs:389`) ; écoute contrôlée à volume égalisé (LUFS/RMS) ; séparation Zone 1 pure (`rp-core`/`rp-synth`) vs Zone 2 shell (`cpal`/`egui`).

---

## Décision

1. **Exécution strictement incrémentale (Décision 1) :**
   Les évolutions sont découpées en **quatre incréments séquentiels**, chacun exigeant une **approbation individuelle expresse du Maintainer** avant son démarrage :
   - **Incrément 1 — Instrumentation et diagnostic baseline :** exclusivement mesures et instrumentation (métriques wait-free de latence/tampons WASAPI, profil Peak/dBTP/RMS/LUFS des SoundFonts, histogramme de vélocité de l'AKAI MPK Mini, test de silence 10 s pour dénormaux), **sans aucune correction fonctionnelle P0**.
   - **Incrément 2 — Indépendance Freeplay, souris, chemin MIDI direct, retour visuel et bugs identifiés :** ouverture sans MIDI + rafraîchissement des ports + résolution sidecar SF2 ; poussée directe du callback `midir` vers `SpscProducer` (suppression de `thread::sleep(500 µs)`) ; second anneau SPSC UI->Audio avec possession persistante des producteurs et masque `[u8; 128]` (`BIT_MIDI | BIT_MOUSE`) sur le même canal (refus du canal séparé, validé par **Fourier** au Tour 2) ; `KeyboardLayout::hit_test` pur ; remplacement d'`ActiveNotes` par `PianoState` (retour d'intensité accessible ne reposant pas sur la seule couleur) ; repeint orienté événements ; correction du fallback (`rp_freeplay.rs:220-243`), de `SPSC_CAPACITY = 2048`, de `switch_midi_port` (`note_off_all`, pas de `join()` bloquant sur UI, `recovery_epoch`) et du sub-blocking multicanal (`output.rs:389`).
   - **Incrément 3 — Gain staging, volume, courbes de vélocité et qualité sonore :** `MasterGain` lissé, `VelocityCurve`, metering pic/clipping et harnais *anti-Goodhart* sur les nouveaux modules DSP.
   - **Incrément 4 — Validation physique, performance et évaluation des critères `ADR 0011` :** benchmark physique bare metal sur Windows natif (AKAI MPK Mini en développement ; Casio 88 touches en validation finale) et vérification des seuils `ADR 0011`.

2. **Gain staging, `MasterGain` et politique de limitation (Décision 2) :**
   - Introduire un `MasterGain` réglable et lissé par échantillon (`alpha = exp(-1 / (tau * fs))`) dans `rp-synth`, piloté sans verrou via `AtomicU32`, accompagné d'un indicateur de pic et de clipping (`AtomicU32`).
   - Un limiteur de sécurité stéréo lié ne sera introduit **que sur preuves empiriques** de clipping.
   - **Aucun lookahead** ne sera introduit sans justification empirique et approbation expresse du Maintainer.

3. **Courbes de vélocité (`VelocityCurve`) dans `rp-core` (Décision 3) :**
   - Définir `VelocityCurve::Neutral` comme courbe par défaut, préservant l'**identité stricte** des valeurs MIDI (`v_out == v_in` pour tout `0..=127`).
   - Offrir des profils configurables (incluant `Mini-Keys` pour le développement sur AKAI MPK Mini).
   - Tout plancher minimal éventuel (destiné à contourner la coupure `NON_AUDIBLE = 1.0e-3` de `rustysynth`) doit être **explicite, opt-in et strictement séparé** de `Neutral`.
   - Synchroniser la courbe entre l'audio et `PianoState` afin de préserver la cohérence entre retour visuel et synthèse.

4. **Interaction souris sur les touches virtuelles (Décision 4) :**
   - La vélocité d'un clic souris est déterminée par la **position verticale Y dans la touche** : haut de la touche doux, bas de la touche fort.
   - Le hit-testing priorise les touches noires sur les blanches et garantit un `NoteOff` systématique lors d'un glissando, d'un relâchement hors fenêtre ou d'une perte de focus.

5. **Maintien intégral des restrictions `ADR 0011` / `ADR 0006` (Décision 5) :**
   - `rustysynth`, `cpal`, `unsafe_code = "forbid"`, `LICENSE` MIT et `engine/deny.toml` sont intégralement préservés.
   - Aucune modification relative à WASAPI (`IAudioClient3`), `timeBeginPeriod` (`ADR 0006 DEC-09`) ou `cpal/audio_thread_priority` (risque `MPL-2.0`) n'est autorisée sans preuves empiriques sur Windows natif et approbation expresse du Maintainer.
   - Aucun démarrage de M3/R07 ; aucune extension vers WebAssembly ou mobile.

6. **Réserves techniques obligatoires (gouvernance de rigueur) :**
   - **Chemin de swap (`EngineSwapSlots`) :** l'ajout d'un `AtomicBool` en *fast-path* évite de toucher au mutex en régime stationnaire, mais **n'élimine pas complètement le mutex du chemin audio** ; il est **interdit de qualifier ce chemin de *lock-free*** tant qu'un `try_lock` subsiste dans le callback RT.
   - **Unités acoustiques :** ne jamais confondre atténuation relative (`dB`) et niveau absolu de sortie (`dBFS`), ni présenter des estimations comme des mesures réalisées.
   - **Preuve RT :** les tests `dhat` (`0` allocation) doivent couvrir `render_stereo_callback`, les deux anneaux SPSC, `MasterGain` et `try_swap_on_rt`.

## Conséquences

- Préserve intégralement l'historique et les engagements de l'[ADR 0011](0011-arquitetura-sintese-rustysynth-e-soundfonts-sf2.md) sans rupture de contrat ni dépendance nouvelle.
- Impose une discipline mesurée (*Measure first*) : l'Incrément 1 produit les données objectives manquantes avant toute retouche fonctionnelle ou DSP.
- Élimine les risques de sur-ingénierie (pas de lookahead prématuré, pas d'`IAudioClient3` non prouvé, pas de fork `rustysynth`, pas de sub-blocking MIDI temps réel hors M3/R07).
- Chaque incrément demeure bloqué jusqu'à autorisation individuelle du Maintainer.

## Sources

- Manuel de référence : [`georgi/dsp-for-vibecoders`](https://github.com/georgi/dsp-for-vibecoders) (Préface, Chapitres 1–15, Rules #1–#15, Annexe A.1–A.4).
- ADRs liés : [ADR 0003](0003-motor-musical-m0-r01.md), [ADR 0005](0005-midi-fisico-e-calibracao-m0-r02.md), [ADR 0006](0006-arquitetura-ui-sintese-e-persistencia-grill-003.md), [ADR 0007](0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md), [ADR 0008](0008-synth-engine-e-ring-spsc-m2-r05.md), [ADR 0011](0011-arquitetura-sintese-rustysynth-e-soundfonts-sf2.md).
- Code audité : [`rp_freeplay.rs`](../../engine/crates/rp-render/src/bin/rp_freeplay.rs), [`keyboard.rs`](../../engine/crates/rp-render/src/keyboard.rs), [`output.rs`](../../engine/crates/rp-synth/src/output.rs), [`rustysynth_backend.rs`](../../engine/crates/rp-synth/src/rustysynth_backend.rs), [`recovery.rs`](../../engine/crates/rp-synth/src/recovery.rs), [`rt_zero_alloc.rs`](../../engine/crates/rp-synth/tests/rt_zero_alloc.rs), [`midir_backend.rs`](../../engine/crates/rp-midi/src/midir_backend.rs), [`inbound.rs`](../../engine/crates/rp-midi/src/inbound.rs), [`spsc.rs`](../../engine/crates/rp-midi/src/spsc.rs), [`state.rs`](../../engine/crates/rp-core/src/state.rs), [`engine/deny.toml`](../../engine/deny.toml).
- Miroir multilingue public : [`docs/fr/architecture/adr-0012-audio-freeplay.md`](../../docs/fr/architecture/adr-0012-audio-freeplay.md) (parité `pt-BR`, `en-US`, `zh-TW`).
