> **Idioma:** [Français](../../../fr/planning/grill-003/01-revised-roadmap.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-003/01-revised-roadmap.md) · [繁體中文](../../../zh-TW/planning/grill-003/01-revised-roadmap.md)

# GRILL 003 — Roadmap Revisado M0–M5 e Escopo da Fase 2

- **Referência:** Deliberações `DEC-01` a `DEC-11` ([ADR 0006](../../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md), [ADR 0007](../../../../.ai/adr/0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md)) e [Dossiê GRILL 003](00-dossier.md).
- **Princípio:** Fatias verticais testáveis, escopo v1 enxuto (sem inchaço silencioso), núcleo `rp-core` 100 % headless e `unsafe_code = "forbid"`.

---

## 1. Marcos v1 (M0–M5)

| Marco | Escopo aprovado v1 | Critério de saída objetivo |
|---|---|---|
| **M0 (R01–R02)** *(em conclusão)* | `rp-core`, `rp-midi` (`Loopback` + `MidirBackend`), `rp-midi-probe`, CI 3 SOs (`ADR 0005`), bancada física Windows + AKAI MPK Mini Mk II (`D10`/`D13`). | Medições bare metal p50/p99 registradas em `docs/*/benchmarks/m0-calibration.md`. |
| **M1 (R03–R04)** — *Teclado e Free Play visual* | **Spike de 2 dias `DEC-01`** (`egui`/`eframe` `wgpu`: AccessKit/teclado + quebra +35 % i18n + 60 fps). Evolução `rp-core` (canais + Canal 9 GM, `ProgramChange`, `PitchBend`, `PedalState(u8)`, `rp-core::theory` base); `rp-render` (`VisualRole` em aberto, zoom simples 88/faixa, etiquetas `None`/`English` — `DEC-05`); `VirtualKeyboard` por scancode físico. | MPK ou teclado PC acende teclas em < 1 frame; spike `DEC-01` validado. |
| **M2 (R05–R06)** — *Síntese e Free Play sonoro* | Auditoria `rustysynth` (licença, MSRV, árvore transitiva) + benchmark CPU/qualidade atrás de `trait SynthEngine` (`DEC-02`); `NullSynth` headless; ring-buffer **SPSC lock-free** MIDI→áudio; `cpal`; 1 SF2 permissivo auditado (`DEC-03`). | Free Play audível com latência e2e p99 medida em bare metal Windows (`DEC-10`). |
| **M3 (R07–R08)** — *Sequencer, Falling Notes e Metrônomo* | Parser MIDI defensivo (limites rígidos, zero `unwrap()`, fuzzing); `TempoMap` + `MusicalClock` monotônico (sem PLL) + `latency_offset_us`; `FallingNotes` com culling temporal e teto de retângulos; metrônomo clique simples (`TimeSignature`, `DEC-07`); benchmark 60 fps. | Arquivo `.mid` toca sincronizado com notas caindo a ≥ 60 fps constantes e metrônomo alinhado. |
| **M4 (R09–R10)** — *Prática guiada e Biblioteca local* | `Watch & Listen` + `MelodyPractice` (`CC64` estrito na avaliação, livre na síntese — `DEC-08`, `SilenceOnPause`); `HandAssigner` (ME/MD/Ambas); scanner local `.mid/.midi` (proteção symlink, chave dupla `file_sha256` + `chart_fingerprint`); catálogo inicial DP/CC0 + gate de CI (`DEC-03`); `trait SessionSink` + SQLite 3 WAL local-first (`DEC-04`). | Prática completa 100 % offline com biblioteca local e persistência SQLite WAL. |
| **M5 (R11–R12)** — *Ritmo, Acordes, Progresso e `laravel/`* | `RhythmPractice` (`DEC-08`) + `SessionFact` + progresso básico; `ChordDetector` com slash-bass (`C/E`) ON por padrão + CC64 (`DEC-06`); `laravel/` distribuidor de catálogo DP/CC0 + receptor *append-only* unidirecional de `SessionFact` sem caminhos locais (`DEC-04`, auth opcional `DEC-10`); deploy Terraform. | Operação 100 % offline + sincronização unidirecional e catálogo web operacionais. |

---

## 2. Escopo Explicitamente Adiado para a Fase 2 (M6+)

- **Modos & pedagogia:** `Recital`, gráficos avançados (curvas top-3), telemetria fina nota-a-nota (`C16` completo), `AutoShiftToBestOctave`.
- **Teoria & etiquetas (pós-M4 / Fase 2):** Solfejo fixo e móvel (`MinorSolfegeMode::LaBased` padrão — `DEC-06`), graus da escala (`1/2/3`), oitavas, 2ª aba de etiquetas, presets extras de zoom (`18`/`25`/`49`/`61`/`76`/`Custom`).
- **MIDI & Áudio:** `MidiOutputBackend` externo, Key Lights (`D8`), `SysEx`, `BankSelect`, gravador multipista `.mid`, 7 padrões de bateria no metrônomo, SoundFonts de usuário com UI, PLL (somente se entrar faixa de áudio pré-gravada).
- **Formatos & UX:** `MusicXML`/`.kar`/partitura, multi-touch completo (acordes 5 dedos), WCAG AAA, finalização dos 3 idiomas na UI desktop, release/QA RT completo Linux/macOS e mobile (iOS/Android).
- **Design:** Identidade visual dedicada (`DEC-11`), acoplada aos tokens `VisualRole` existentes.
