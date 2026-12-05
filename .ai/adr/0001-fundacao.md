# ADR 0001 — Fundação Técnica (Laravel Rust, Docker e Terraform)

- **Status:** Aprovado (PR #2, `bb324c1`)
- **Data:** 2026-12-05
- **Decisor:** Maintainer

## Contexto

O la Rust Piano precisa de uma fundação limpa, reproduzível e segura em WSL Debian antes de iniciar decisões e implementações musicais (MIDI, áudio, síntese e interface).

## Decisão

1. **Plataforma web em `laravel/`:** Laravel for Rust `0.2.0` (Rust edition `2024`, MSRV `1.99`) com Inertia + React + TypeScript + Tailwind CSS, sem PHP no runtime da aplicação.
2. **Containers:** `laravel/Dockerfile` multi-stage (`node:24-slim` + `rust:1.100-slim-trixie` + `debian:trixie-slim`), usuário não-root `laravel` (`uid=10001`), `read_only`, `cap_drop: ALL`, healthcheck em `/up` e `compose.yaml` com serviço único `app`.
3. **Infraestrutura como Código:** `infra/terraform/` mantida logicamente separada da aplicação (Terraform `>= 1.17.0, < 2.0.0`), validada apenas em modo somente leitura (`fmt`, `init -backend=false`, `validate`).
4. **Decisões adiadas explicitamente:** nenhum banco de dados, cache, fila ou provedor de nuvem foi adotado como definitivo. As decisões `D1–D14` em `docs/fr/planning/grill-002/09-maintainer-approval.md` permanecem pendentes de aprovação do Maintainer.

## Consequências

- Execução local e em container funciona sem dependências externas (`SESSION_DRIVER=memory`, `CACHE_STORE=memory`, `QUEUE_CONNECTION=sync`).
- Testes originais do framework (`cargo test`) exigem banco efêmero (`postgres:18-alpine`) por conta de `.refresh_database()` em `laravel/src/testing.rs`.
- Pipelines de aplicação e infraestrutura evoluem de forma independente.

## Fontes

- `README.md`
- `laravel/Cargo.toml`, `laravel/Dockerfile`, `compose.yaml`
- `infra/terraform/versions.tf`
- `docs/fr/planning/grill-002/09-maintainer-approval.md`
