> **Idioma:** [Français](../../fr/guides/git-hooks.md) · **Português (BR)** · [English (US)](../../en-US/guides/git-hooks.md)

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

### `pre-push` (seletivo por área modificada)

- `engine/**`: `cargo clippy --workspace --all-targets --locked -- -D warnings` + `cargo test --workspace --locked`
- `laravel/{Cargo.toml,Cargo.lock,src/**,tests/**}`: `cargo clippy --all-targets --locked -- -D warnings`
- `laravel/{package.json,package-lock.json,tsconfig.json,resources/**}`: `npm --prefix laravel run types:check`
- `infra/terraform/**/*.tf`: `terraform -chdir=infra/terraform fmt -check -recursive`
- `.ai/**` e `docs/**`: `scripts/check-ai-governance.sh` e `python3 scripts/check-docs-i18n.py`

### O que permanece exclusivamente no GitHub Actions

`cargo audit`, `cargo deny`, `cargo test` de `laravel/` (PostgreSQL efêmero), build Docker multi-stage, Hadolint, Trivy, SBOM CycloneDX e publicação GHCR.

---

## Regras para WSL, AGY e OpenCode

- Sempre executar `lefthook install`, `git commit` e `git push` no **WSL Debian** (evitar misturar `git.exe` Windows com hooks WSL).
- `no_tty: true` está ativo em `lefthook.yml` para saída determinística e legível por **AGY** e **OpenCode**.
- **Nunca utilizar `--no-verify`**: em caso de falha, corrigir a causa raiz e commitar novamente.
