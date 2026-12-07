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
| 14 | EXEC 013 — Consolidação OhMyRust e governança | em curso | Branch `chore/exec-013-ohmyrust-consolidacao`. Skills OhMyRust 0.1.0 (MIT) consolidadas em `.ai/skills/ohmyrust/` (+ espelho `.agents/skills/`, `PROVENANCE.md`); `.gitignore` += `*.tfstate*` (0 states rastreados). Gate `engine/`: fmt/test/audit pass (score 90); clippy bloqueado por ambiente (`pkg-config`/ALSA ausentes — sem alteração de código); `cargo-deny`/`machete` degraded (não instalados, por restrição). |

## Melhorias em aberto

- `RAW_BOOL_PARAM` ×2 em `engine/crates/rp-core/src/state.rs:97,109` (audit OhMyRust, score 90/100) — corrigir em rodada própria, código intocado nesta EXEC.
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
