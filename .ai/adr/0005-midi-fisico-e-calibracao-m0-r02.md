# ADR 0005 — Entrada MIDI Multiplataforma, Bancada Dual e Calibração M0/R02

- **Status:** Aprovado (EXEC 012 — M0/R02)
- **Data:** 2026-12-05
- **Decisor:** Maintainer

## Contexto

Com `rp-core` e `rp-midi` (loopback) entregues na M0/R01 (`ADR 0003`), o projeto precisa suportar entrada MIDI física de forma multiplataforma (Linux, macOS e Windows), preservar o núcleo 100 % testável em modo headless, manter `unsafe_code = "forbid"` e estabelecer uma metodologia reproduzível de calibração em bancada bare metal.

## Decisão

1. **D4 (Backend MIDI):** adotar `midir 0.11.2` (MIT) atrás de `trait MidiBackend` sob feature opcional `physical-midi` (`default = []`), mantendo o modo headless com **zero dependências externas ativas**.
2. **D5 (Bancada dual):** medições de latência e jitter musicais ocorrem **exclusivamente em bare metal** (nunca via Docker ou `usbipd-win` no WSL2); Docker/WSL ficam restritos a testes headless, throughput e memória.
3. **D6 (Portabilidade multiplataforma):** arquitetura multiplataforma desde a origem (Linux ALSA, macOS CoreMIDI, Windows WinMM via `midir`), distinguindo explicitamente **portabilidade arquitetural** de **compatibilidade empiricamente validada**.
4. **D10 (Hipóteses de latência):** metas tratadas como hipóteses mensuráveis; em R02 distinguem-se explicitamente *wakeup jitter*, *intervalos inter-evento*, *descartes na fila de software* e *latência física* (e2e com áudio entra somente em M2/R06).
5. **D13 (`timeBeginPeriod` no Windows — pendência fundamentada):** preservado `unsafe_code = "forbid"` no workspace `engine/`. Não existe crate segura amplamente mantida no ecossistema Rust que encapsule `timeBeginPeriod`/`timeEndPeriod` sem FFI `unsafe` própria; portanto, o toggle ON/OFF de `timeBeginPeriod` fica registrado como **pendência fundamentada**, enquanto `rp-midi-probe --bench-timer` mede o jitter baseline do relógio monotônico em qualquer SO de forma 100 % segura.
6. **D14 (Bancada inicial verificada empiricamente):** `Dell Inc. Vostro 3520`, `12th Gen Intel Core i7-1255U` (10 cores / 12 threads), `15.69 GiB` RAM utilizável (`16 GB` físicos), `Windows 11 Pro Build 26300`, áudio `Cirrus Logic High Definition Audio` / `Intel Smart Sound`, controladora `AKAI MPK Mini Mk II` (`VID_09E8&PID_0045`).
7. **CI multiplataforma (Opção B):** matriz `ubuntu-latest`, `windows-latest` e `macos-latest` em `.github/workflows/app-ci.yml` validando `--features physical-midi`, `cargo audit` e `cargo deny` (`all-features = true` nos 3 targets), preservando os 3 gates agregadores.

## Consequências

- `rp-core` e `rp-midi` headless permanecem 100 % independentes do SO e de drivers de áudio/MIDI.
- `rp-midi-probe.exe` é gerado automaticamente pelo CI Windows como artefato para execução bare metal pelo Maintainer.
- Zero `unsafe` introduzido no workspace `engine/`.

## Fontes

- `engine/crates/rp-midi/Cargo.toml`, `engine/crates/rp-midi/src/{inbound,midir_backend}.rs`, `engine/crates/rp-midi/src/bin/rp-midi-probe.rs`
- `engine/deny.toml`, `.github/workflows/app-ci.yml`
- `docs/fr/benchmarks/m0-calibration.md`, `docs/pt-BR/benchmarks/m0-calibration.md`, `docs/en-US/benchmarks/m0-calibration.md`
