# ADR 0011 — Arquitetura de Síntese (`rustysynth`/`cpal`), SoundFonts SF2 e Bancada Física Dual (GRILL 004)

- **Status:** Aprovado (GRILL 004 — `Q1`–`Q7` e `R2-Q1`–`R2-Q4`)
- **Data:** 2026-12-08
- **Decisor:** Maintainer
- **Auditoria e consolidação:** Étienne — L'Artisan du Code (com handoff M2/R05 do OpenCode)

## Contexto

Com [ADR 0006](0006-arquitetura-ui-sintese-e-persistencia-grill-003.md) (`DEC-02`/`DEC-03`), [ADR 0007](0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md), [ADR 0008](0008-synth-engine-e-ring-spsc-m2-r05.md) (M2/R05 entregue e mergeado no PR #30), [ADR 0009](0009-politica-cache-rust.md) e [ADR 0010](0010-fundacao-catalogo-musical-laravel.md), o projeto precisa consolidar a arquitetura de síntese de áudio, a política de SoundFonts SF2 e o protocolo de validação física dual antes de iniciar **M2/R06** — preservando integralmente `LICENSE` MIT, [engine/deny.toml](../../engine/deny.toml), `unsafe_code = "forbid"`, operação 100 % offline e separação `engine/` ↔ `laravel/`.

A investigação GRILL 004 (4 subagentes especializados em modo somente leitura + auditoria direta do código M2/R05 mergeado) comprovou:

1. `rustysynth` (`MIT`, 0 dependências transitivas, Rust puro) é o único sintetizador SF2 maduro compatível com `engine/deny.toml` (`oxisynth`, `fluidsynth`/`fluidlite` e `xsynth-core` são LGPL; `fundsp` não é sampler SF2).
2. O parser upstream registrou bugs de robustez contra `.sf2` malformados (`sinshu/rustysynth#64`, `#57`, `#56`) e rejeita `.sf3` (Ogg Vorbis), exigindo validação defensiva pré-alocação antes de `SoundFont::new`.
3. Entre os bancos GM 128 + Canal 9 auditados, apenas `FluidR3_GM.sf2` (~148 MB) e `MuseScore_General.sf2` (~206 MB) mantêm linhagem MIT pura elegível; `TimGM6mb` (GPLv2), `FreePats` (GPLv3+ incompleto), `Salamander` (apenas piano), `Arachno` e `SGM-V2.01` foram rejeitados; `GeneralUser GS` foi descartado como padrão v1 por licença não-SPDX e ressalva explícita de proveniência de samples.
4. A bancada física Windows passa a integrar dois teclados: **AKAI MPK Mini Mk II** (25 teclas) e **CASIO USB-MIDI** (`VID_07CF / PID_6803`, `Status OK`, reconhecido com 88 teclas; modelo exato, captura MIDI e pedais físicos pendentes de validação).

## Decisão

1. **Stack de síntese e saída de áudio (`Q1`, `R2-Q2` — aprovação condicional aos gates de R06):**
   - Adotar `rustysynth` (`MIT`, 0 deps) atrás de `rp-synth::SynthEngine` (feature opcional `rustysynth`) e `cpal` (`Apache-2.0`, feature opcional `audio-output` sem expor `asio`/`jack`/`pipewire`/`pulseaudio`) atrás de `trait AudioOutput`.
   - **Auditoria prévia obrigatória:** todas as dependências (e suas árvores transitivas, licenças, MSRV e status de `unsafe`) devem ser formalmente auditadas via `cargo deny check` e revisão direta antes da adoção efetiva em R06.
   - **Gates obrigatórios no início de R06 (sem confundir compatibilidade teórica com validação empírica):**
     1. Auditoria direta do código-fonte da versão fixada de `rustysynth` (zero `unsafe`, status de `#56/#57/#64`, visibilidade de `SynthesizerSettings`, dispatch de `CC64`/`CC66`/`CC67`/`CC120–123`);
     2. Prova automatizada de **0 alocações** no caminho RT (`render` + eventos MIDI) usando **`dhat`** (`MIT OR Apache-2.0`) exclusivamente em `[dev-dependencies]` — preservando 100 % **`unsafe_code = "forbid"`** no workspace `engine/` (descartado `assert_no_alloc` por licença `BSD-1-Clause`, fora do `engine/deny.toml`);
     3. Ponte planar→intercalada zero-alloc em `RustySynthEngine` e descarte/drop de `Synthesizer`/`Arc<SoundFont>` fora da thread de áudio (fila *reaper*);
     4. Validação do custo de pior caso da recuperação (`recover_all`/`sweep` em [recovery.rs](../../engine/crates/rp-synth/src/recovery.rs): 32 CCs + 2.048 `note_off` + `reset`) dentro do callback de áudio;
     5. Benchmark de CPU, polifonia (`64`/`128`/`256` vozes), memória RSS/pico e tempo de carga a frio.

2. **Seleção do SoundFont SF2 padrão v1 (`Q2` / `DEC-03`):**
   - Finalistas exclusivos: **`FluidR3_GM.sf2`** vs **`MuseScore_General.sf2`** (ambos MIT, GM 128 + Canal 9).
   - A presença no Debian **não** é evidência suficiente de licenciamento. A escolha definitiva depende de: (a) auditoria primária dos arquivos upstream de licença e proveniência das samples (`COPYING`/`README`/`MuseScore_General_Sample_Sources.csv` + subchunks `INFO` do `.sf2` exato), (b) benchmark de carga/RAM/CPU em `rustysynth`, e (c) avaliação sonora soberana do Maintainer na bancada física Windows.

3. **Empacotamento sidecar, manifesto SHA-256 e operação offline (`Q3`, `R2-Q2`, `R2-Q3`):**
   - Proibido commitar `.sf2` bruto no Git, proibido `include_bytes!()` e proibido servir o SF2 padrão via `laravel/` na v1.
   - Versionar `engine/assets/soundfonts/manifest.json` com proveniência em 2 camadas (licença do pacote + auditoria das samples internas, espelhando `ADR 0010 DP-05`), tamanho e SHA-256.
   - **Proibida implementação criptográfica própria:** verificação SHA-256 em `engine/` via crate auditado **`sha2`** (`MIT OR Apache-2.0`, já presente em `laravel/Cargo.lock`), sem `unsafe` no workspace.
   - Hidratação dev/CI fora do Git via **GitHub Release dedicada de ativos imutáveis** sob controle do Maintainer; teto defensivo v1 fixado em **`MAX_SF2_BYTES = 256 MiB` (`268.435.456` bytes)** (`R2-Q3`).
   - Release desktop empacota o `.sf2` como *sidecar* (`assets/soundfonts/`) para funcionamento **100 % offline desde a primeira execução**, com carregamento assíncrono em thread de fundo (`NullSynth` mantendo `egui` a 60 fps até o swap lock-free).

4. **Validação defensiva pré-alocação e fuzzing (`Q4`):**
   - Validar teto rígido de tamanho (`MAX_SF2_BYTES` + `Read::take(MAX + 1)`), SHA-256 (`sha2`) e estrutura RIFF/`sfbk` em Rust puro **antes** de alocar buffers de samples ou invocar `SoundFont::new` (rejeitando `.sf3`, chunks ímpares `rustysynth#56`, divisibilidade inválida de tabelas `phdr`/`pbag`/`inst`/`ibag`/`shdr`, *metadata bombs* `#64/#57` e `sample_rate == 0`).
   - Executar `SoundFont::new` em thread de trabalho sob `catch_unwind`, registrando explicitamente que **`catch_unwind` não equivale a isolamento de processo** (não captura OOM abort) — razão pela qual a validação pré-alocação de tamanho e estrutura é obrigatória.
   - Incluir alvo de fuzzing contínuo (`cargo-fuzz`) para o carregador SF2 em M2/M3.

5. **Evolução incremental de contrato e auditoria complementar do R05 (`Q5`, `R2-Q1`, `R2-Q4`):**
   - Preservar integralmente o R05 entregue no PR #30; incorporar em R06 os ajustes identificados na auditoria do código mergeado:
     - [spsc.rs](../../engine/crates/rp-midi/src/spsc.rs): alargar `kind` em `hi: AtomicU64` de 2 para **3 bits** (`(hi >> 20) & 0x7`) para transportar `ProgramChange` e `PitchBend` no mesmo slot atômico lock-free de 128 bits (zero `unsafe`);
     - [recovery.rs](../../engine/crates/rp-synth/src/recovery.rs): normalizar `event.message.normalize()` em `apply_event` (`NoteOn(vel=0)` → `NoteOff`); restaurar tabela de programas ativos `[u8; 16]` após `recover_all` (não no `finalize`);
     - [engine.rs](../../engine/crates/rp-synth/src/engine.rs): adicionar `program_change`, `pitch_bend` e `note_off_all(immediate)` ao `SynthEngine`; emular `CC66` Sostenuto (e opcionalmente `CC67`) sem alocações no adaptador `rp-synth` se ausentes no `rustysynth`;
     - [midi.rs](../../engine/crates/rp-core/src/midi.rs) e [state.rs](../../engine/crates/rp-core/src/state.rs): evoluir `MidiMessage` (2/3 bytes), `PianoState` multi-canal (Canal 9 percussão), `PedalState(u8)` e tabela GM 128; normalizar `BankSelect` (`CC0`/`CC32`) em `.mid` para **GM1 puro** (Banco 0 melódico + Banco 128 Canal 9) na v1 (`R2-Q4`, mantendo `BankSelect` completo na Fase 2 `DEC-07`);
     - [rp_freeplay.rs](../../engine/crates/rp-render/src/bin/rp_freeplay.rs): substituir hardcode `"MPK"` por seleção explícita multi-dispositivo (`--midi-port` + seletor, `R2-Q1`), aplicar `normalize()` e sincronizar destaque visual com `PianoState`.

6. **Meta de latência física, amostragem e Bancada Física Dual Windows (`Q6`, `R2-Q1`):**
   - Meta de aceite bare metal Windows (`i7-1255U`, `16 GB` RAM, `Windows 11 Pro`): **latência física e2e nominal `≤ 10 ms` e `p99 ≤ 20 ms`**, com `0` underruns e `0` descartes em sessão sustentada.
   - **Amostragem obrigatória:** **`N ≥ 100`** ataques para **calibração preliminar** e **`N ≥ 1.000`** ataques para **benchmark definitivo de latência**.
   - **Distinção metodológica (Verdade FIRST):** jamais confundir timestamps internos de software (`MonotonicClock`/SPSC/período de callback) com a **latência física ponta-a-ponta `MIDI → som`** (`keystroke → sound onset`); medir e reportar ambos separadamente por equipamento, subtraindo/documentando a latência própria de cada controlador.
   - Somente se `cpal` em WASAPI shared mode exceder `p99 ≤ 20 ms`, autoriza-se avaliação de backend WASAPI `IAudioClient3` atrás de `trait AudioOutput` (preservando `unsafe_code = "forbid"` em `engine/`).
   - **Bancada Física Dual Windows** (Berrio permanece desenvolvimento e investigação): validar **AKAI MPK Mini Mk II (25 teclas)** e **CASIO USB-MIDI (`VID_07CF/PID_6803`, 88 teclas)** em reconhecimento/seleção, calibração de extensões, velocity, polifonia, pedais conforme capacidade física, comparação sonora dos SF2 finalistas e latência/estabilidade.

7. **Incorporação do Handoff do OpenCode (M2/R05 → Étienne):**
   - M2/R05 entregue e mergeado (PR #30, `41b4284`), sem pendências de implementação no worktree anterior.
   - Pendências herdadas sob responsabilidade de Étienne (arquitetura, motor Rust e DevSecOps): 2 avisos `RAW_BOOL_PARAM` em `engine/crates/rp-core/src/state.rs:97,109`, 4 avisos RustSec `unmaintained` no `eframe` (`ttf-parser`, `zbus_names`, `zvariant`, `zvariant_derive`), pendência fundamentada `D13` (`timeBeginPeriod` sem `unsafe`), e preservação integral das mitigações documentadas em [pitfalls.md](../pitfalls.md) (#7 `audit-check` `checks: write`, #8 flake do runner `macos-latest`, #9 `egui-wgpu/default` + smoke `--check-gpu`).

8. **Alinhamento antecipado `engine/` ↔ `laravel/` e preservação integral do roadmap (`Q7`):**
   - `rp-core` é o único dono canônico de `chart_fingerprint` v1 (vetores *golden* compartilhados); o schema lógico de `SessionFact` (`fact_id` idempotente, `tempo_scale_bps`, sem caminhos locais) será congelado antes de M4 (`SessionSink` SQLite), mantendo o endpoint em M5 (`ADR 0010 DP-02`); rejeição SMPTE (`division & 0x8000 == 0`) e refinamentos de `/manifest` serão coordenados com Laurent.
   - Permanecem integralmente preservados no roadmap M0–M5: calibração MIDI, benchmarks de carga (Cenários 3, 4, 5 e Bancada B Docker), empacotamento desktop/container, infraestrutura Terraform (`infra/terraform/`) e entrega integradora final **R13**.
   - **Documentação pública:** o dossiê público do GRILL 004 em `docs/` fica adiado até a conclusão da internacionalização quadrilíngue (`zh-TW`) pelo OpenCode.

## Consequências

- Mantém 100 % `LICENSE` MIT, `engine/deny.toml` permissivo, `unsafe_code = "forbid"` (inclusive na instrumentação de alocações via `dhat`) e zero criptografia própria (`sha2`).
- Blinda o carregador SF2 antes da alocação e define critérios objetivos e reproduzíveis para áudio real, polifonia em 88 teclas e latência física `MIDI → som`.
- Consolida o handoff do motor Rust para Étienne sem interferir no catálogo `laravel/` (Laurent) nem na tradução `zh-TW` em `docs/` (OpenCode); R06 permanece pronto e bloqueado até autorização expressa do Maintainer.

## Fontes

- [ADR 0003](0003-motor-musical-m0-r01.md), [ADR 0005](0005-midi-fisico-e-calibracao-m0-r02.md), [ADR 0006](0006-arquitetura-ui-sintese-e-persistencia-grill-003.md), [ADR 0007](0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md), [ADR 0008](0008-synth-engine-e-ring-spsc-m2-r05.md), [ADR 0009](0009-politica-cache-rust.md), [ADR 0010](0010-fundacao-catalogo-musical-laravel.md)
- [Fila de Entregas](../fila.md), [Pitfalls](../pitfalls.md), [Regras](../regras.md)
- [engine/Cargo.toml](../../engine/Cargo.toml), [engine/deny.toml](../../engine/deny.toml), [rp-core/src/midi.rs](../../engine/crates/rp-core/src/midi.rs), [rp-core/src/state.rs](../../engine/crates/rp-core/src/state.rs), [rp-midi/src/spsc.rs](../../engine/crates/rp-midi/src/spsc.rs), [rp-synth/src/engine.rs](../../engine/crates/rp-synth/src/engine.rs), [rp-synth/src/recovery.rs](../../engine/crates/rp-synth/src/recovery.rs), [rp_freeplay.rs](../../engine/crates/rp-render/src/bin/rp_freeplay.rs)
- [Estratégia de Benchmarks GRILL 002 (fr)](../../docs/fr/planning/grill-002/06-benchmark-strategy.md), [Roadmap GRILL 002 (fr)](../../docs/fr/planning/grill-002/08-development-roadmap.md), [Roadmap Revisado GRILL 003 (fr)](../../docs/fr/planning/grill-003/01-revised-roadmap.md)
