# ADR 0004 — Proteção Local de Desenvolvimento (Lefthook + Gitleaks)

- **Status:** Aprovado (EXEC 011)
- **Data:** 2026-12-05
- **Decisor:** Maintainer

## Contexto

O monorepo **La Rust Piano** reúne múltiplos ecossistemas (`engine/` em Rust, `laravel/` em Rust + TypeScript/Vite Plus, `infra/terraform/` em HCL, documentação trilíngue e governança `.ai/`). Precisamos de uma barreira local rápida antes de `git commit` e `git push` que evite envio de código fora de padrão ou vazamento acidental de segredos, sem poluir a raiz com `node_modules` e sem substituir os gates obrigatórios do CI.

## Decisão

1. **Gerenciador de hooks:** **Lefthook** (`evilmartians/lefthook`, licença **MIT**, versão mínima fixada `2.3.1`), binário único sem runtime extra, com `lefthook.yml` na raiz e `no_tty: true` para compatibilidade com WSL, AGY e OpenCode.
2. **Detecção local de segredos:** **Gitleaks** CLI (`gitleaks/gitleaks`, licença **MIT**, versão validada `8.30.1`), via `gitleaks protect --staged --redact --no-banner`.
3. **Modo `pre-commit` check-only sobre o índice staged:** nenhuma ferramenta modifica arquivos automaticamente no hook; Rust e Terraform validam exatamente os blobs staged (`git show ":$f"` via `scripts/check-staged-fmt.sh`), preservando 100% arquivos parcialmente staged (`git add -p`).
4. **Modo `pre-push` seletivo:** executa `clippy` + `cargo test` em `engine/`, `clippy` em `laravel/`, `types:check` no frontend e `terraform fmt` apenas quando arquivos da respectiva área fazem parte do push.
5. **Reuso com o CI:** `scripts/check-ai-governance.sh` e `scripts/check-docs-i18n.py` são compartilhados entre `lefthook.yml` e `.github/workflows/app-ci.yml`.
6. **Independência dos pipelines:** `cargo audit`, `cargo deny`, `cargo test` de `laravel/` (Postgres efêmero), Docker, Hadolint, Trivy, SBOM e releases permanecem exclusivamente nos workflows independentes do GitHub Actions (`ADR 0002`).

## Consequências

- Feedback local em milissegundos/poucos segundos antes do commit/push, sem uso de `--no-verify`.
- Ferramentas instaladas e executadas no mesmo ambiente WSL Debian onde operam Git, AGY e OpenCode.
- Hooks locais complementam o CI; os 3 gates obrigatórios no GitHub Actions continuam soberanos.

## Fontes

- `lefthook.yml`, `scripts/check-ai-governance.sh`, `scripts/check-staged-fmt.sh`, `scripts/check-docs-i18n.py`
- `docs/fr/guides/git-hooks.md`, `docs/pt-BR/guides/git-hooks.md`, `docs/en-US/guides/git-hooks.md`
- `.github/workflows/app-ci.yml`
