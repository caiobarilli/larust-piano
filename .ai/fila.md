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
| 11 | EXEC 012 — M0/R02 Entrada MIDI Física e Calibração | em curso | `MidirBackend` (`physical-midi`), `rp-midi-probe`, CI Linux/Win/macOS, `ADR 0005`; aguarda bancada física MPK. |
| 12 | Aprovação D3, D7–D9, D11–D12 + UI gráfica (D2) | pendente | `docs/fr/planning/grill-002/09-maintainer-approval.md` (D7/D8 bloqueiam R03; D2 UI bloqueia R04). |

## Melhorias em aberto

- Ativar integração nativa Docker Desktop ↔ WSL Debian (para uso de `docker` sem `.exe`).
- Configurar proteção de branch (ruleset) na `main` com os 3 gates obrigatórios.
- Avaliar instalação de `build-essential` e `gh` CLI no WSL Debian.
