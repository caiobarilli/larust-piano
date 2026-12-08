> **Language:** [Français](../../../fr/planning/grill-003/01-revised-roadmap.md) · [Português (BR)](../../../pt-BR/planning/grill-003/01-revised-roadmap.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-003/01-revised-roadmap.md)

# GRILL 003 — Revised M0–M5 Roadmap and Phase 2 Scope

- **Reference:** Approved decisions `DEC-01`–`DEC-11` ([ADR 0006](../../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md), [ADR 0007](../../../../.ai/adr/0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md)) and [GRILL 003 Dossier](00-dossier.md).
- **Principle:** Testable vertical slices, lean v1 scope (no silent scope creep), 100% headless `rp-core`, and `unsafe_code = "forbid"`.

---

## 1. v1 Milestones (M0–M5)

| Milestone | Approved v1 Scope | Objective Exit Criterion |
|---|---|---|
| **M0 (R01–R02)** *(closing)* | `rp-core`, `rp-midi` (`Loopback` + `MidirBackend`), `rp-midi-probe`, 3-OS CI (`ADR 0005`), Windows bare-metal bench + AKAI MPK Mini Mk II (`D10`/`D13`). | Bare-metal p50/p99 measurements recorded in `docs/*/benchmarks/m0-calibration.md`. |
| **M1 (R03–R04)** — *Keyboard & Visual Free Play* | **2-day spike `DEC-01`** (`egui`/`eframe` `wgpu`: AccessKit/keyboard + +35% i18n wrap + 60 fps). Evolve `rp-core` (channels + Ch 9 GM, `ProgramChange`, `PitchBend`, `PedalState(u8)`, base `rp-core::theory`); `rp-render` (open `VisualRole`, simple 88/range zoom, `None`/`English` labels — `DEC-05`); physical scancode `VirtualKeyboard`. | MPK or PC keyboard highlights keys in < 1 frame; `DEC-01` spike passed. |
| **M2 (R05–R06)** — *Synthesis & Audible Free Play* | Audit `rustysynth` (license, MSRV, transitive tree) + CPU/quality benchmark behind `trait SynthEngine` (`DEC-02`); headless `NullSynth`; **lock-free SPSC** MIDI→audio ring buffer; `cpal`; 1 audited permissive SF2 (`DEC-03`). | Audible Free Play with bare-metal Windows e2e p99 latency recorded (`DEC-10`). |
| **M3 (R07–R08)** — *Sequencer, Falling Notes & Metronome* | Defensive MIDI parser (hard caps, zero `unwrap()`, fuzzing); `TempoMap` + monotonic `MusicalClock` (no PLL) + `latency_offset_us`; `FallingNotes` with temporal culling and rectangle cap; simple click metronome (`TimeSignature`, `DEC-07`); 60 fps benchmark. | `.mid` playback synchronized with falling notes at sustained ≥ 60 fps and aligned metronome. |
| **M4 (R09–R10)** — *Guided Practice & Local Library* | `Watch & Listen` + `MelodyPractice` (strict `CC64` in evaluation, free in synthesis — `DEC-08`, `SilenceOnPause`); `HandAssigner` (LH/RH/Both); local `.mid/.midi` scanner (symlink guard, dual key `file_sha256` + `chart_fingerprint`); initial PD/CC0 catalog + CI gate (`DEC-03`); `trait SessionSink` + local-first SQLite 3 WAL (`DEC-04`). | Complete 100% offline practice with local library and SQLite WAL persistence. |
| **M5 (R11–R12)** — *Rhythm, Chords, Progress & `laravel/`* | `RhythmPractice` (`DEC-08`) + `SessionFact` + basic progress; `ChordDetector` with slash-bass (`C/E`) ON by default + CC64 (`DEC-06`); `laravel/` as PD/CC0 catalog distributor + unidirectional append-only `SessionFact` receiver without local paths (`DEC-04`, optional auth `DEC-10`); Terraform deploy. | 100% offline operation + unidirectional sync and web catalog operational. |

---

## 2. Explicitly Deferred to Phase 2 (M6+)

- **Modes & pedagogy:** `Recital`, advanced graphs (top-3 curves), fine note-by-note telemetry (full `C16`), `AutoShiftToBestOctave`.
- **Theory & labels (post-M4 / Phase 2):** Fixed and movable solfege (`MinorSolfegeMode::LaBased` default — `DEC-06`), scale degrees (`1/2/3`), octaves, 2nd label tab, extended zoom presets (`18`/`25`/`49`/`61`/`76`/`Custom`).
- **MIDI & Audio:** External `MidiOutputBackend`, Key Lights (`D8`), `SysEx`, `BankSelect`, multi-track `.mid` recorder, 7 drum patterns in metronome, user SoundFonts with UI, PLL (only if pre-recorded audio backing tracks are added).
- **Formats & UX:** `MusicXML`/`.kar`/sheet music, full multi-touch (5-finger chords), WCAG AAA, full 3-locale desktop UI review, full Linux/macOS RT release QA, and mobile (iOS/Android).
- **Design:** Dedicated visual identity (`DEC-11`), plugged into existing `VisualRole` tokens.
