# Fila de Entregas

Teto: 70 linhas

Estado: `feito`, `em curso` ou `pendente`.

| # | Entrega | Estado | Resumo / Evidência |
|---|---|---|---|
| 1 | RECONs Synthesia (001–009) + Grill 001/002 | feito | PR #1 (`a011924`). 28 docs em `docs/research/synthesia/` e `docs/planning/`. Bootstrap `infra/terraform/`. |
| 2 | EXEC 006 — Fundação Laravel Rust, Docker e Terraform | feito | PR #2 (`bb324c1`). `laravel-rust 0.2.0`, multi-stage Docker não-root (`larust-piano-app`), Terraform `1.17.3` validado, `README.md`. |
| 3 | RECON 010 + PLAN 001 — Engenharia, Skills e DevSecOps | feito | Referência PHParrot auditada; matriz de skills e estratégia DevSecOps aprovadas. |
| 4 | EXEC 008 — Fase 1 (Segurança `vgpu`) | feito | Remoção de `vgpu`/`@vgpu/wgsl`, landing page mínima, `npm audit` = 0 vulnerabilidades, Docker validado. |
| 5 | EXEC 008 — Fase 2 (Governança `.ai/`) | feito | `.ai/` + ADRs + skills próprias com symlinks em `.agents/skills/` (AGY + OpenCode). |
| 6 | EXEC 008 — Fase 3 (Seleção de Skills Externas) | em curso | Auditoria concluída; aguarda aprovação individual do Maintainer antes da instalação. |
| 7 | EXEC 008 — Fases 4 e 5 (CI/CD, DevSecOps e Release GHCR) | feito (aguarda CI no PR) | Workflows com gates agregadores, Hadolint, Cargo Audit/Deny, Trivy, SARIF, SBOM, Dependabot e estratégia GHCR (`ADR 0002`). |
| 8 | Aprovação D1–D14 (Arquitetura Musical e Infra) | pendente | `docs/planning/grill-002/09-maintainer-approval.md`. |

## Melhorias em aberto

- Ativar integração nativa Docker Desktop ↔ WSL Debian (para uso de `docker` sem `.exe`).
- Configurar proteção de branch (ruleset) na `main` após primeira execução verde dos workflows no GitHub Actions.
- Avaliar instalação de `build-essential` e `gh` CLI no WSL Debian.
