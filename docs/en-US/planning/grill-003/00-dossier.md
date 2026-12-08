> **Language:** [Français](../../../fr/planning/grill-003/00-dossier.md) · [Português (BR)](../../../pt-BR/planning/grill-003/00-dossier.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-003/00-dossier.md)

# GRILL 003 — Consolidated Dossier (Musical Experience and Functional Architecture)

- **Date:** 2026-12-07
- **Orchestrator:** Étienne — L'Artisan du Code
- **Methodology:** 4 sequential rounds × 4 complementary subagents (16 total participations: Functional/UX, static reverse engineering via REA 7.0.0 + Ghidra 12.2, Architecture/Independent Design, Devil's Advocate critical audit).
- **Governance:** Zero proprietary code copied, zero resources extracted, zero licensing/protection analysis, visual identity kept **strictly open** (`DEC-11`).
- **Status:** Decisions `DEC-01` through `DEC-11` are formally approved by the Maintainer and recorded in [ADR 0006](../../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md) and [ADR 0007](../../../../.ai/adr/0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md).

---

## 1. Coverage of the 10 Reference Captures `[OBS]`

| Capture | Observed Screen | Key Controls & Facts | Round(s) |
|---|---|---|---|
| `IMG (1)` | Song practice selection | `Watch & Listen`, `Hands, colors & instruments`; 3×3 grid (`Melody`, `Rhythm`, `Recital` × `0/10` LH, `0/10` RH, `0/15` Both = 105 pts); 4 tabs (`Instructions`, `Progress Summary`, `Line Graph`, `Scores`). PT-BR UI defect: tight wrap and low contrast on `0/10`. | R3, R4 |
| `IMG (2)` | Settings → `Advanced` + sidebar navigation (8 sections) | 7 general toggles (`Reduce Motion`, `Particles`, `Fanfare`, `Benchmark` [translated `"Referência"`], `Touchscreen`, `What's New`, `Recently Played`) + 6 `MIDI Data` toggles (`Program Change`, `Bank Select`, `SysEx`, `Pedal`, `Zero Volume Key Lights`, `Force Unique Track Channels`) + `Reset`. Commercial unlock screen excluded from La Rust Piano. | R1, R4 |
| `IMG (3)` | Settings → `Gameplay` | 7 HUD toggles (`Menu Bar`, `Title`, `Score`, `Praise`, `Paused Prompt`, `Progress Loss`, `Auto-Hide Cursor`); execution (`Play All Input`, `Note Volume`, `Background`, `Auto-Octave`, `Labels`, `High Contrast Labels`, `Silence on Pause`); `Melody Practice` (`Continue when all held`, `Wrong notes stop song`, `Next-note helper dots`). | R3, R4 |
| `IMG (4)` | Settings → `Songs` | Creation folder `(None)`; watched directories (`Desktop`, `Documents`, `Music`); `184` built-in songs; `Help` and `+` buttons. | R3, R4 |
| `IMG (5)` | Settings → `Music Devices` | Input: `Virtual Piano` (`18` keys), `MPK Mini Mk II` (`25` keys). Output: `Built-in MIDI Synthesizer` (`All`), `MPK Mini Mk II` (`Off`), `Microsoft GS Wavetable Synth` (`All` — dual-synth flanging risk `[INFERIDO]`). | R1, R4 |
| `IMG (6)` | `Free Play` — GM Selector + top bar + keyboard | Top bar (`Record`, `- 120 BPM +`, `Metronome`, `Gear`, `Zoom`, `La`, `Fullscreen`); 16 GM families × 8 = 128 programs; keyboard showing 29 visible keys (`C3–E5`), vertical B/C and E/F guides. | R1, R2 |
| `IMG (7)` | `Free Play` → Gear | `Color & Instrument`, `Recorded Tracks`, `Chord Name` (+ diatonic Roman numeral), `Key Signature` (circle of fifths) + `Major` → `C Major`. | R2, R4 |
| `IMG (8)` | `Free Play` → Metronome | Volume (`100%`) + `Disabled` and 7 rhythm patterns (`4/4 Rock 1/2/Off-beat/Bossanova`, `3/4 Rock Waltz 1/2`, `4/4 Clap`). | R1 |
| `IMG (9)` | `Free Play` → Zoom/Range | Drag-to-pan, 5 presets (`18`, `25`, `All 88`, `My Keyboard`, `Custom`; no `61` preset), `-`/`+` and `◀`/`▶`. | R2 |
| `IMG (10)` | `Free Play` → `La` (Labels) | 2 tabs (`Key Labels` / `Note Labels`), 8 modes (none, octaves, virtual mapping `A/W/S`, English `C/C#/D`, fixed solfege, movable solfege, scale degrees `1/2/3`, simple names `C/D/E`), "only my notes" toggle (PT-BR text overflow observed), `Label Size` (`+0`). | R2, R4 |

---

## 2. Static REA + Ghidra 12.2 Evidence Summary vs RECONs 001–009 `[OBS]`

- **Correction to RECON 009 `C13` (`FUN_140333e70`):** The BASS loader does not reject `BASSMIDI <= 2.4.14`; `BASS_MIDI_GetVersion` is optional and the string is only logged when absent. All 25 BASS pointers (`0x1405188a0..0x140518960`) are confirmed; short messages go via `BASS_MIDI_StreamEvents(RAW|NORSTATUS)`, `SysEx` is discarded in `MidiCommOutBass`, and `BASS_ChannelSetSync(BASS_SYNC_STALL=6)` is used exclusively for `+4 ms` buffer expansion without loading `BASS_ChannelGetPosition`.
- **Correction to RECON 009 `C15` (QPC Clock):** `FUN_14039406c` is CRT `__security_init_cookie`. The actual musical clock derives from `FUN_14038f360` (`QPC`) + `FUN_14038f37c` (`QPF`) → `FUN_1400063b0` (`steady_clock::now()`) → `FUN_1400bdb50` (`60000000 / bpm`, cursor frozen on pause) — 100% pure QPC.
- **Update vs historical docs (R3):** In v10.9 (`FUN_140018090`), `Gameplay.NoteWindowUs = 400000` (400 ms) and `NoteWindowUsAfterFirst = 30000` (30 ms) (superseding `165/95 ms` from an old changelog); `184` built-in songs.
- **Keyboard, labels, and chords (R2):** Internal millikey coordinates (`0..52000`), standard physical piano proportions (22.5 mm / 13 mm / 148 mm); closed 182-label dictionary rasterized via GDI+ HiDPI (`Label_win32.cpp`); O(1) 4096-entry (`2^12`) chord lookup table **without slash-bass (`C/E`) notation**.
- **Persistence and library (R3):** Hybrid SQLite 3 WAL (`users`, `settings WITHOUT ROWID`, `recorded_tracks`, `recorded_events`) + XML (`scores` 15 fields, `songProgressCache`, `recentSongs`, `bookmarks2`, `folders`, `fingers`) + `:memory:` SQLite FTS4 index (`NATNOCASE`, MD5, 10 indices); progress computed as the **average of top-3 attempts** (`FUN_140256190`).
- **Settings, themes, shortcuts, and i18n (R4):** 157 keys across 4 layers (defaults → `machine` → SQLite `settings` → `override`); `Graphics.ReduceMotion` queries `SPI_GETCLIENTAREAANIMATION (0x1042)`; declarative XML themes validated against default tokens; merged `default_bindings` + `bindings`; XML i18n with automatic English fallback (explaining untranslated strings in captures).
- **Documented unknowns `[DESCONHECIDO]` (non-blocking for clean-room):** Binary contents of the 7 `beat*` patterns in `.rsrc`, individual call-sites of the 6 MIDI flags, 5 `blackOffsetMm` offsets, `AutoShiftToBestOctave` algorithm, CC64 handling in chord tree, internal hit/miss loop in `PlayingState::Update`, weights in `FUN_140255f40`, internal MIDI encoding in `<Binding>`.

---

## 3. Traceability Matrix (Fronts × Captures × Roadmap)

| GRILL 003 Front | Captures | `main` (`M0`) State `[OBS]` | v1 Target (M0–M5) / Phase 2 (M6+) |
|---|---|---|---|
| **1. UX / Modes / Free Play** | `IMG 1, 5, 6, 7` | Outside M0 | **v1:** Lean Free Play, `Watch & Listen`, `Melody`, `Rhythm`; **Phase 2:** `Recital`, recording. |
| **2. Keyboard & Theory** | `IMG 6, 7, 9, 10` | `PianoState`/`ActiveChord` in `rp-core` | **v1:** `rp-core::theory`, simple 88/range zoom, `None`/`English` labels (M1), scancode `VirtualKeyboard`, slash-bass + CC64 `ChordDetector` (M5); **Phase 2:** solfege, degrees, extra presets. |
| **3. MIDI & Instruments** | `IMG 2, 5, 6` | `rp-midi` (`midir` single input, no `0xC0`/`0xE0`) | **v1:** `ProgramChange`, `PitchBend`, per-channel `PianoState` (Ch 9 GM), `PedalState(u8)`, internal synth; **Phase 2:** MIDI-out, Key Lights (`D8`), `SysEx`, `BankSelect`. |
| **4. Musical Engine** | `IMG 6, 8` | `Clock`/`FakeClock`, `mpsc::sync_channel` | **v1:** `TempoMap`, monotonic `MusicalClock` (no PLL), simple click metronome (`TimeSignature`), lock-free SPSC; **Phase 2:** 7 drum patterns, `.mid` recorder. |
| **5. Learning & Evaluation** | `IMG 1, 3` | Outside M0 | **v1:** Pure `Evaluator` in `rp-core`, strict `CC64` in evaluation / free in audio, `HandAssigner`, `SessionFact`; **Phase 2:** `Recital`, top-3 graphs. |
| **6. Settings & Accessibility** | `IMG 2, 3, 10` | Trilingual docs, no desktop UI | **v1:** WCAG AA 4.5:1, `VisualRole` tokens, `Reduce Motion`, keyboard nav, typed i18n keys (+35%); **Phase 2:** full multi-touch, WCAG AAA, full 3-locale desktop UI. |
| **7. Library & Licensing** | `IMG 4` | `laravel/` 0.2.0 (`/version`) | **v1:** `.mid/.midi` scanner, dual key `file_sha256` + `chart_fingerprint`, PD/CC0 catalog + CI gate; **Phase 2:** `MusicXML`/`.kar`. |
| **8. Architecture** | All | `engine/` MIT + `unsafe_code="forbid"` + `deny.toml` | See [ADR 0006](../../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md). |
| **9. Visual Identity** | All | Open | Decoupled via `VisualRole` (`DEC-11`), zero Synthesia copying. |
| **10. Roadmap** | All | M0/R01 done; M0/R02 bench pending | See [Revised Roadmap](01-revised-roadmap.md). |

---

## 4. Critical Architecture Review and Approved Decisions (`DEC-01`–`DEC-11`)

1. **`DEC-01` (`D2-UI`):** `egui`/`eframe` (`wgpu`) behind 100% data-driven `rp-render`, gated on a **2-day technical spike** (AccessKit + keyboard navigation, +35% i18n text wrapping, sustained 60 fps).
2. **`DEC-02` (`D3`):** Keep `unsafe_code = "forbid"` and strict `deny.toml` whitelist in `engine/`; audit `rustysynth` (license, MSRV, transitive tree) and benchmark CPU/quality behind `trait SynthEngine` before any FFI/LGPL exception.
3. **`DEC-03` (`D9`):** 1 permissively licensed audited `.sf2` SoundFont + initial catalog strictly PD/CC0 validated by manifest and CI gate.
4. **`DEC-04` (`D12`/`XXX-3`):** **Local-first SQLite 3 (WAL)** behind `trait SessionSink`. In v1, `laravel/` acts strictly as PD/CC0 catalog distributor and unidirectional append-only receiver of `SessionFact` (no user `.mid` uploads or local paths).
5. **`DEC-05` (`D7`):** M1 delivers only `None` and `English` (`C/C#/D`); solfege, degrees, and octaves move to post-M4.
6. **`DEC-06` (Theory):** `ChordDetector` with slash-bass (`C/E`) ON by default (toggleable) and `MinorSolfegeMode::LaBased`.
7. **`DEC-07` (v1 MIDI/Metronome):** MIDI input + internal synth + simple click metronome in v1; MIDI-out, Key Lights (`D8`), `SysEx`, `BankSelect`, multi-track recorder, and drum patterns in Phase 2.
8. **`DEC-08` (`D11`):** `Watch & Listen`, `MelodyPractice` (strict `CC64` in logical evaluation, free in audio synthesis), and `RhythmPractice` → `SessionFact` in v1; `Recital`, `MusicXML`, and advanced graphs in Phase 2.
9. **`DEC-09` (`D13`):** Zero `unsafe` (`ADR 0005`), no `timeBeginPeriod` until bare-metal MPK calibration proves need.
10. **`DEC-10` (`D6`/`XXX-4`):** Continuous 3-OS CI (`ADR 0005`), initial RT release/QA focused on Windows in v1, anonymous local profiles (optional remote auth only in M5).
11. **`DEC-11` (Visual Identity):** Kept strictly open and decoupled via `VisualRole` until a dedicated Design round.

### Cross-Cutting Security and Robustness Requirements
- Defensive MIDI parser (hard size/track/event caps, zero `unwrap()`, CI fuzzing).
- Per-frame rectangle cap in `SceneFrame` against "Black MIDI" files.
- Symlink-loop protection in local directory scanner.
- Sync privacy: `chart_fingerprint` + aggregated metrics only.
