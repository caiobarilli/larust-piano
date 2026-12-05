> **Language:** [Français](../../fr/guides/git-hooks.md) · [Português (BR)](../../pt-BR/guides/git-hooks.md) · **English (US)**

# Local Development Protection — Git Hooks (Lefthook + Gitleaks)

**La Rust Piano** uses **Lefthook** (MIT license) and **Gitleaks** (MIT license) as local guardrails before `git commit` and `git push`. These hooks complement the GitHub Actions pipelines and never replace their required gates (`ADR 0002`, `ADR 0004`).

---

## Validated versions

| Tool | Pinned version | License | Recommended path (Linux / WSL) |
| --- | --- | --- | --- |
| **Lefthook** | `2.3.1` (`min_version: 2.3.1`) | MIT | `~/.local/bin/lefthook` |
| **Gitleaks** | `8.30.1` | MIT | `~/.local/bin/gitleaks` |

---

## Installation (Linux `x86_64` — validated on Debian/WSL2, no `sudo`, with SHA256)

> Lefthook and Gitleaks also publish official binaries for macOS and Windows (not yet empirically validated in this repository).

1. Install **Lefthook `v2.3.1`**:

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

2. Install **Gitleaks `v8.30.1`**:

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

3. Activate hooks in the repository:

```bash
lefthook install
```

---

## How it works

### `pre-commit` (strictly *check-only*, preserves `git add -p`)

No hook command automatically rewrites files on disk: Rust, Terraform, `.ai/`, and Gitleaks checks inspect **the exact staged content in the Git index** (`git show ":$f"` / `gitleaks protect --staged`).

| Job | Trigger | Check |
| --- | --- | --- |
| `secrets-gitleaks` | Always | `gitleaks protect --staged --redact --no-banner` |
| `rust-fmt-staged` | `{engine,laravel}/**/*.rs` | `scripts/check-staged-fmt.sh rust` (`rustfmt --edition 2024 --check`) |
| `terraform-fmt-staged` | `infra/terraform/**/*.tf` | `scripts/check-staged-fmt.sh terraform` (`terraform fmt -check -`) |
| `frontend-check` | `laravel/resources/**/*.{ts,tsx,js,jsx,css}` | `npm --prefix laravel run check` (`vp check`) |
| `ai-governance` | `.ai/**`, `.agents/**`, `scripts/check-ai-governance.sh` | `scripts/check-ai-governance.sh --staged` |
| `docs-i18n` | `docs/**`, `README.md`, `infra/terraform/README.md`, `scripts/check-docs-i18n.py` | `python3 scripts/check-docs-i18n.py` |

### `pre-push` (selective by modified area)

- `engine/**`: `cargo clippy --workspace --all-targets --locked -- -D warnings` + `cargo test --workspace --locked`
- `laravel/{Cargo.toml,Cargo.lock,src/**,tests/**}`: `cargo clippy --all-targets --locked -- -D warnings`
- `laravel/{package.json,package-lock.json,tsconfig.json,resources/**}`: `npm --prefix laravel run types:check`
- `infra/terraform/**/*.tf`: `terraform -chdir=infra/terraform fmt -check -recursive`
- `.ai/**` and `docs/**`: `scripts/check-ai-governance.sh` and `python3 scripts/check-docs-i18n.py`

### Kept exclusively in GitHub Actions

`cargo audit`, `cargo deny`, `laravel/` `cargo test` (ephemeral PostgreSQL), multi-stage Docker build, Hadolint, Trivy, CycloneDX SBOM, and GHCR release publishing.

---

## WSL, AGY, and OpenCode rules

- Always run `lefthook install`, `git commit`, and `git push` inside **WSL Debian** (avoid mixing Windows `git.exe` with WSL hooks).
- `no_tty: true` is enabled in `lefthook.yml` for deterministic, clean output in **AGY** and **OpenCode**.
- **Never use `--no-verify`**: on failure, fix the root cause and commit again.
