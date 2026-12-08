> **Idioma:** [Français](../../fr/guides/git-hooks.md) · **Português (BR)** · [English (US)](../../en-US/guides/git-hooks.md) · [繁體中文](../../zh-TW/guides/git-hooks.md)

# Proteção Local de Desenvolvimento — Git Hooks (Lefthook + Gitleaks)

**La Rust Piano** utiliza **Lefthook** (licença MIT) e **Gitleaks** (licença MIT) como barreira local antes de `git commit` e `git push`. Os hooks complementam os pipelines do GitHub Actions sem nunca substituir seus gates obrigatórios (`ADR 0002`, `ADR 0004`).

---

## Versões validadas

| Ferramenta | Versão fixada | Licença | Caminho recomendado (Linux / WSL) |
| --- | --- | --- | --- |
| **Lefthook** | `2.3.1` (`min_version: 2.3.1`) | MIT | `~/.local/bin/lefthook` |
| **Gitleaks** | `8.30.1` | MIT | `~/.local/bin/gitleaks` |

---

## Instalação (Linux `x86_64` — validado em Debian/WSL2, sem `sudo`, com SHA256)

> Lefthook e Gitleaks também disponibilizam binários oficiais para macOS e Windows (ainda não validados empiricamente neste repositório).

1. Instalar **Lefthook `v2.3.1`**:

```bash
VER="2.3.1"
ASSET="lefthook_${VER}_Linux_x86_64.gz"
TMP=$(mktemp -d)
curl -fsSL "https://github.com/evilmartians/lefthook/releases/download/v${VER}/${ASSET}" -o "$TMP/$ASSET"
curl -fsSL "https://github.com/evilmartians/lefthook/releases/download/v${VER}/lefthook_checksums.txt" -o "$TMP/checksums.txt"
(cd "$TMP" && grep "  ${ASSET}$" checksums.txt | sha256sum -c -)
gunzip -c "$TMP/$ASSET" > "$TMP/lefthook"
install -m 0755 "$TMP/lefthook" "$HOME/.local/bin/lefthook"
rm -rf "$TMP"
```

2. Instalar **Gitleaks `v8.30.1`**:

```bash
VER="8.30.1"
ASSET="gitleaks_${VER}_linux_x64.tar.gz"
TMP=$(mktemp -d)
curl -fsSL "https://github.com/gitleaks/gitleaks/releases/download/v${VER}/${ASSET}" -o "$TMP/$ASSET"
curl -fsSL "https://github.com/gitleaks/gitleaks/releases/download/v${VER}/gitleaks_${VER}_checksums.txt" -o "$TMP/checksums.txt"
(cd "$TMP" && grep "  ${ASSET}$" checksums.txt | sha256sum -c -)
tar -xzf "$TMP/$ASSET" -C "$TMP"
install -m 0755 "$TMP/gitleaks" "$HOME/.local/bin/gitleaks"
rm -rf "$TMP"
```

3. Ativar os hooks no repositório:

```bash
lefthook install
```

---

## Funcionamento

### `pre-commit` (modo estritamente *check-only*, preserva `git add -p`)

Nenhum comando reescreve arquivos no disco automaticamente: as verificações de Rust, Terraform, `.ai/` e Gitleaks inspecionam **exatamente o conteúdo staged no índice Git** (`git show ":$f"` / `gitleaks protect --staged`).

| Job | Gatilho | Verificação |
| --- | --- | --- |
| `secrets-gitleaks` | Sempre | `gitleaks protect --staged --redact --no-banner` |
| `rust-fmt-staged` | `{engine,laravel}/**/*.rs` | `scripts/check-staged-fmt.sh rust` (`rustfmt --edition 2024 --check`) |
| `terraform-fmt-staged` | `infra/terraform/**/*.tf` | `scripts/check-staged-fmt.sh terraform` (`terraform fmt -check -`) |
| `frontend-check` | `laravel/resources/**/*.{ts,tsx,js,jsx,css}` | `npm --prefix laravel run check` (`vp check`) |
| `ai-governance` | `.ai/**`, `.agents/**`, `scripts/check-ai-governance.sh` | `scripts/check-ai-governance.sh --staged` |
| `docs-i18n` | `docs/**`, `README.md`, `infra/terraform/README.md`, `scripts/check-docs-i18n.py` | `python3 scripts/check-docs-i18n.py` |

### `pre-push` (seletivo por área modificada + vigilância de cache Rust)

- `engine/**`: `cargo clippy --workspace --all-targets --locked -- -D warnings` + `cargo test --workspace --locked`
- `laravel/{Cargo.toml,Cargo.lock,src/**,tests/**}`: `cargo clippy --all-targets --locked -- -D warnings`
- `laravel/{package.json,package-lock.json,tsconfig.json,resources/**}`: `npm --prefix laravel run types:check`
- `infra/terraform/**/*.tf`: `terraform -chdir=infra/terraform fmt -check -recursive`
- `.ai/**` e `docs/**`: `scripts/check-ai-governance.sh` e `python3 scripts/check-docs-i18n.py`
- **Sempre (`rust-cache-advisory`, `ADR 0009`):** `scripts/check-rust-cache.py` — alerta informativo e **não bloqueante** (`exit 0` garantido, mesmo em caso de erro interno ou ausência de Python 3) quando os artefatos compilados do worktree atual ultrapassam **`600 MB` decimais SI (`600.000.000` bytes)**.

---

## Política de cache Rust (`ADR 0009`)

- **Estritamente não destrutivo:** nenhum hook, script do repositório ou agente de IA remove caches ou artefatos automaticamente.
- **Resolução efetiva:** `cargo metadata --no-deps --offline --format-version 1` resolve `target_directory` e `build_directory` do worktree atual (com fallback explícito `PARCIAL` caso indisponível).
- **Visão acumulada local com isolamento:** `git worktree list --porcelain` soma exclusivamente os diretórios `<worktree>/{engine,laravel}/target` de worktrees irmãos na mesma máquina, sem jamais ler código-fonte, `.env`, `.cargo/config.local.toml` ou credenciais alheias. `CARGO_HOME/{registry,git}` e o espaço livre do disco são exibidos separadamente como contexto da máquina.
- **Segurança de links e estados explícitos:** symlinks POSIX e junctions/reparse points NTFS (Windows) jamais são seguidos para fora do escopo autorizado; hardlinks e raízes sobrepostas são deduplicados; toda medição é classificada como `COMPLETA`, `PARCIAL` (`>=`) ou `INDISPONIVEL`.
- **Manutenção manual segura (preservando cache incremental útil):**
  - Inspecionar sem apagar: `cargo clean --dry-run` ou `python3 scripts/check-rust-cache.py --verbose`
  - Remover perfis pesados preservando `debug/` e `incremental/`: `cargo clean --release` · `cargo clean --doc`
  - Limpar apenas os crates internos preservando dependências compiladas: `cargo clean --workspace` · `cargo clean -p <crate>`
  - Limpeza completa manual apenas quando necessário: `cargo clean` (evitar caso um `build-dir` externo ainda esteja compartilhado entre worktrees)
- **Distinção frente ao GC nativo do Cargo `>= 1.88`:** o binário `cargo` realiza garbage collection nativo apenas sobre o cache global `$CARGO_HOME/{registry,git}` (configurável pelo usuário via `cache.auto-clean-frequency`), independentemente da nossa proibição de limpeza automática por hooks, scripts e agentes.
- **Compatibilidade multi-SO (Windows, Linux, macOS):** implementado em Python 3 stdlib (zero dependências externas) com seleção de interpretador `python3` / `py -3` / `python` no `lefthook.yml`. Validado empiricamente em Linux (Debian 13) e coberto por 16 testes sintéticos (`python3 scripts/test_check_rust_cache.py`) simulando Linux, macOS e Windows (junctions NTFS, unidades distintas, `CARGO_HOME`).

### O que permanece exclusivamente no GitHub Actions

`cargo audit`, `cargo deny`, `cargo test` de `laravel/` (PostgreSQL efêmero), build Docker multi-stage, Hadolint, Trivy, SBOM CycloneDX e publicação GHCR.

---

## Regras para WSL, AGY e OpenCode

- Sempre executar `lefthook install`, `git commit` e `git push` no **WSL Debian** (evitar misturar `git.exe` Windows com hooks WSL).
- `no_tty: true` está ativo em `lefthook.yml` para saída determinística e legível por **AGY** e **OpenCode**.
- **Nunca utilizar `--no-verify`**: em caso de falha, corrigir a causa raiz e commitar novamente.
