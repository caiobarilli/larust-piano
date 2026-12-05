# ADR 0002 — Estratégia de CI/CD, DevSecOps e Releases GHCR

- **Status:** Aprovado (EXEC 008)
- **Data:** 2026-12-05
- **Decisor:** Maintainer

## Contexto

O projeto precisa de pipelines independentes (aplicação, containers e infraestrutura Terraform), segurança desde a fundação e checks obrigatórios na `main` que não fiquem eternamente pendentes quando um PR altera apenas parte do repositório.

## Decisão

1. **Workflows independentes com Gates Agregadores:**
   - `app-ci.yml` -> `App CI Gate`
   - `containers.yml` -> `Containers Gate`
   - `infra-terraform.yml` -> `Infra Terraform Gate`
   - Cada workflow dispara em todo `pull_request` (sem `paths:` no trigger), detecta arquivos alterados num job `changes` leve, executa apenas os jobs pertinentes e finaliza com um job agregador (`if: always()`) que falha em qualquer `failure` ou `cancelled`.
2. **Hardening de CI/CD:** todas as actions pinadas por SHA completo (40 hex), `permissions: contents: read` por padrão, `persist-credentials: false`, `timeout-minutes` e `concurrency` por branch. Permissões elevadas (`security-events: write`, `packages: write`, `contents: write`) ficam isoladas em jobs dedicados.
3. **DevSecOps:** `cargo audit`, `cargo deny` (`laravel/deny.toml`), `npm audit --omit=dev --audit-level=high`, Hadolint (`.hadolint.yaml`), Trivy (`image` e `config`, bloqueando `HIGH,CRITICAL` corrigíveis), upload SARIF e SBOM CycloneDX.
4. **Releases e GHCR (`release.yml`):** acionado exclusivamente por tags semânticas `v*.*.*` criadas pelo Maintainer. Condiciona a publicação de `ghcr.io/caiobarilli/larust-piano` (tags semver + digest) e da GitHub Release (com SBOM CycloneDX anexado) à aprovação prévia do `security-gate`.

## Consequências

- Checks obrigatórios na proteção da `main` ficam reduzidos a 3 gates determinísticos que sempre concluem.
- Nenhuma imagem é publicada em PRs ou commits comuns na `main`.
- `terraform apply` permanece fora da automação.

## Fontes

- `.github/workflows/app-ci.yml`, `containers.yml`, `infra-terraform.yml`, `release.yml`
- `.github/dependabot.yml`, `.hadolint.yaml`, `laravel/deny.toml`
