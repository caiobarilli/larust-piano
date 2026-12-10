# Fila de Entregas

Teto: 70 linhas

Estado: `feito`, `em curso` ou `pendente`.

| # | Entrega | Estado | Resumo / Evidência |
|---|---|---|---|
| 1 | RECONs Synthesia (001–009) + Grill 001/002 | feito | PR #1 (`a011924`). 28 docs em `docs/{fr,pt-BR,en-US}/`. Bootstrap `infra/terraform/`. |
| 2 | EXEC 006 — Fundação Laravel Rust, Docker e Terraform | feito | PR #2 (`bb324c1`). `laravel-rust 0.2.0`, multi-stage Docker não-root (`larust-piano-app`), Terraform `1.17.3` validado, `README.md`. |
| 3 | RECON 010 + PLAN 001 — Engenharia, Skills e DevSecOps | feito | Referência PHParrot auditada; matriz de skills e estratégia DevSecOps aprovadas. |
| 4 | EXEC 008 — Segurança `vgpu`, Governança `.ai/` e CI/CD DevSecOps | feito | PR #3 (`6ad662c`). `vgpu` removido, `.ai/` + ADRs 0001/0002, workflows com gates agregadores, Dependabot (PRs #4–#7 mergeados). |
| 5 | EXEC 008 — Fase 3 (Seleção de Skills Externas) | em curso | Auditoria concluída; aguarda aprovação individual do Maintainer antes da instalação. |
| 6 | PLAN 002 — Roadmap Incremental M0–M5 (R01–R13) | feito | Aprovado pelo Maintainer (Opção A: D1, fronteira D2 e abertura de escopo para R01; `ADR 0003`). |
| 7 | EXEC 009 — M0/R01 Fundação do Motor Musical (`engine/`) | feito | PR #8 (`f34c741`). Workspace `engine/` (`rp-core`, `rp-midi` loopback), `app-ci.yml`, Dependabot, `ADR 0003`. |
| 8 | Adendo Licença MIT e Identidade do Projeto | feito | PR #12 (`9b5aa5c`). `LICENSE` MIT na raiz, `license = "MIT"` em `engine/`, `cargo-deny` rigoroso, `README.md` e `ADR 0003`. |
| 9 | EXEC 010 — Internacionalização da documentação (`fr`/`pt-BR`/`en-US`) | feito | PR #13 (`4ec65ad`). `README.md` em `fr-FR` canônico, 90 docs com paridade 1:1, `scripts/check-docs-i18n.py`. |
| 10 | EXEC 011 — Proteção local (Lefthook + Gitleaks) | feito | PR #14 (`1c8c7b9`). `lefthook.yml` (`2.3.1`), `gitleaks` (`8.30.1`), `ADR 0004`, guia trilíngue, retificação SO. |
| 11 | EXEC 012 — M0/R02 Entrada MIDI Física e Calibração | feito | PR #15 (`48ff04a`). `MidirBackend` (`physical-midi`), `rp-midi-probe`, CI 3 SOs, `ADR 0005`. Calibração bare metal executada em 07/12/2026 (Windows nativo, MPK Mini Mk II): timer p99 = 2.487 µs (60 s, 30.483 amostras), captura de 200 eventos com 0 descartes, 56 NoteOn/56 NoteOff, velocidades 1–127. Resultados em `docs/{fr,pt-BR,en-US}/benchmarks/m0-calibration.md`; e2e físico fica para M2/R06 (D10). |
| 12 | GRILL 003 — Arquitetura, Experiência Musical e Roadmap M0–M5 | feito | 4 rodadas × 4 subagentes; `DEC-01` a `DEC-11` aprovadas (`ADR 0006`, `ADR 0007`); dossiê e roadmap trilíngues em `docs/*/planning/grill-003/`. |
| 13 | Spike M1 (`DEC-01` `egui`) + Auditoria `rustysynth` (`DEC-02`) | pendente | Após calibração física M0/R02 no Windows; abre execução M1 no WSL/OpenCode. |
| 14 | EXEC 013 — Consolidação OhMyRust e governança | feito | PR #20 (`94d5c83`). OhMyRust 0.1.0 consolidado (`.ai/skills/ohmyrust/` + symlink), `.gitignore` += `*.tfstate*`, REQs MIDI/GM registrados; gate: fmt/clippy `--all-features`/19 testes PASS. Hotfix RustSec serde_json: PR #21 (`086c5ea`). |
| 15 | EXEC 014 — Calibração física M0/R02 | feito | PR #22 (`750d6f9`). Timer p99 = 2.487 µs (60 s), captura 200 eventos/0 descartes, 56 NoteOn/56 NoteOff. |
| 16 | EXEC 015 — M1/R03+R04: Free Play visual (`DEC-01` spike) | feito | PRs #23/#25 mergeados (`280dc6f`). Validação física no Windows (08/12): janela abre, 88 teclas, `MIDI: MPK Mini Mk II | sounding: 2 | last: E4`, teclas acendem em tempo real (print do Maintainer), etiquetas C1–C8. Hotfix wgpu backends + smoke `--check-gpu` nos 3 SOs. M1 fecha; áudio e2e fica para M2/R06 (D10). |
| 17 | EXEC 016 — M2/R05: contrato `SynthEngine` + ring SPSC (`ADR 0008`) | feito | PR #30 (`41b4284`). `rp-midi::spsc` (átomos puros, sem `unsafe`, 1M eventos 2 threads), `rp-synth` (`SynthEngine`, `NullSynth`, `recover_all`/`pump` D-R05.6). Handoff concluído do OpenCode para Étienne (pendências herdadas registradas no `ADR 0011`). |
| 18 | GRILL 004 — Auditoria `rustysynth`/SF2 e `ADR 0011` | feito | `ADR 0011` aprovado (`Q1`–`Q7`, `R2-Q1`–`R2-Q4`), bancada física dual Windows (MPK 25 + CASIO `VID_07CF/PID_6803` 88 teclas) e plano R06 preparados. |
| 19 | EXEC 017 — Internacionalização integral zh-TW | feito | PRs #34/#35 mergeados (`b4c1980`). 4 locales (`fr`, `pt-BR`, `en-US`, `zh-TW`), `check-docs-i18n.py` verde. |
| 20 | M2/R06 — Motor `rustysynth`, SF2 defensivo, `AudioOutput` e Freeplay | feito | PR #36 mergeado (`ff77250`). Validação prática no Windows (AKAI MPK Mini + MuseScore General SF2) abriu o GRILL 005. |
| 21 | GRILL 005 — Robustez do motor de áudio e Freeplay (`ADR 0012`) | feito | Dossiê `dsp-for-vibecoders` + 2 rodadas Hydrogen (`Fourier` e `Pascal`); `ADR 0012` aprovado em 4 incrementos sequenciais (cada um sob autorização individual). |
| 22 | Governança documental e i18n diferida (`ADR 0013`) | feito | ADRs operacionais em `fr` dentro de `.ai/adr/`; `README.md` e `.ai/fila.md` atualizados; tradução pública diferida para consolidação final sem desativar checks. |
| 23 | `ADR 0012` — Incremento 1: Instrumentação e baseline | feito | PR #38 (`58d9523`). Headless `FluidR3_GM` + Windows `MuseScore_General` (silence 10 s `0,082x`, `0` NaN/Inf/sub, anomalia `vel=96` diagnosticada). Pendentes registradas em `.ai/benchmarks/adr-0012-inc1-baseline.md`. |
| 24 | `ADR 0012` — Incremento 2: Freeplay, mouse, MIDI direto e correções | feito | PR #39 (`492528f`). Freeplay sem MIDI + Refresh + sidecar SF2, `MidirDirectInput` -> SPSC direto, dual SPSC (`BIT_MIDI\|BIT_MOUSE`), `hit_test`, `PianoState` acessível, repaint por eventos, sub-blocking, `SPSC=2048`. |
| 25 | `ADR 0012` — Incremento 3: Gain staging, `MasterGain` e `VelocityCurve` | feito | PR #41 (`65ab4b5`). `MasterGain` suavizado (`tau=15 ms`) + metering peak/clip atômico, `VelocityCurve` (`Neutral`/`MiniKeys`) + floor opt-in, anti-Goodhart + `dhat` 0 alloc. Limiter desativado; SF2 padrão mantido. |
| 26 | `ADR 0012` — Incremento 4: Validação comparativa e critérios `ADR 0011` | em curso | `--bench-inc4` (`N=1000` callbacks, RSS, monotonicidade, Preset `0:0`) executado em `FluidR3_GM` (`141,5 MiB`, `0` inversões, `p99=195,63 us`, `1,54%` CPU, `0/1000` misses). Relatório: `.ai/benchmarks/adr-0012-inc4-validation.md`. Pendente: bancada física Windows, audição SF2 e Casio 88 teclas. |

## Melhorias em aberto

- **Consolidação documental multilíngue final (`ADR 0013`):** sincronizar na etapa final do projeto `docs/{fr,pt-BR,en-US,zh-TW}/` com os ADRs e entregas posteriores ao `ADR 0012` (incluindo `ADR 0013` e Incrementos 1–4 do `ADR 0012`), preservando a paridade 1:1 já existente.

- `RAW_BOOL_PARAM` ×2 em `engine/crates/rp-core/src/state.rs:97,109` (audit OhMyRust, score 90/100) — corrigir em rodada própria, código intocado nesta EXEC.
- Avisos `unmaintained` do RustSec no gráfico do `eframe` (ttf-parser → `skrifa`; zbus/zvariant/zbus_names/zvariant_derive → `zbus` 6.x): informational (exit 0), visíveis como anotações do check; plano de substituição exige decisão do Maintainer (impacta `default_fonts`/`accesskit` no M1).
- Instalar `pkg-config` + `libasound2-dev` no WSL Debian para o clippy `--all-features` do `rp-midi` (alsa-sys) compilar. → **RESOLVIDO 07/12: instalados pelo Maintainer (pkg-config 1.8.1, ALSA 1.2.14); clippy/test --all-features PASS.**

## Requisitos funcionais (REQ) — para planejamento posterior (não implementar agora)

- **REQ 1 — Configuração e calibração MIDI (UI/Settings):** seleção/ativação do dispositivo, ajuste de
  intensidade (velocity), detecção e redefinição de nota mínima/máxima, representação visual das teclas,
  feedback MIDI em tempo real, suporte a 25/49/61/88 teclas. Já contemplado em parte pela GRILL 003:
  zoom 88/faixa e presets 18–76/Custom adiado para Fase 2 (`DEC-05`); Key Lights (`D8`) Fase 2;
  calibração de bancada M0/R02 é separada (bench, ADR 0005). Falta planejar: tela de Settings MIDI v1.
- **REQ 2 — Instrumentos virtuais (GM):** 16 famílias / 128 programas, seleção e troca de timbre em
  tempo real, reprodução por teclado físico e virtual, SoundFonts com licença verificada. Base já
  aprovada: `DEC-02` (`rustysynth` atrás de `trait SynthEngine`), `DEC-03` (1 SF2 permissivo auditado),
  M1 `ProgramChange` + Canal 9 GM, M2 Free Play sonoro. Falta planejar: UI de seleção de programas
  e mapeamento GM 128 (M2/M3, `MidiOutputBackend` externo fica Fase 2).

- Ativar integração nativa Docker Desktop ↔ WSL Debian (para uso de `docker` sem `.exe`).
- Configurar proteção de branch (ruleset) na `main` com os 3 gates obrigatórios.
- Avaliar instalação de `build-essential` e `gh` CLI no WSL Debian.
