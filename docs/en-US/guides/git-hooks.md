> **Language:** [Français](../../fr/guides/git-hooks.md) · [Português (BR)](../../pt-BR/guides/git-hooks.md) · **English (US)** · [繁體中文](../../zh-TW/guides/git-hooks.md)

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

### `pre-push` (selective by modified area + Rust cache advisory)

- `engine/**`: `cargo clippy --workspace --all-targets --locked -- -D warnings` + `cargo test --workspace --locked`
- `laravel/{Cargo.toml,Cargo.lock,src/**,tests/**}`: `cargo clippy --all-targets --locked -- -D warnings`
- `laravel/{package.json,package-lock.json,tsconfig.json,resources/**}`: `npm --prefix laravel run types:check`
- `infra/terraform/**/*.tf`: `terraform -chdir=infra/terraform fmt -check -recursive`
- `.ai/**` and `docs/**`: `scripts/check-ai-governance.sh` and `python3 scripts/check-docs-i18n.py`
- **Always (`rust-cache-advisory`, `ADR 0009`):** `scripts/check-rust-cache.py` — strictly informative, **non-blocking** advisory (`exit 0` guaranteed even on internal errors or missing Python 3) when compiled artifacts in the current worktree exceed **`600 MB` decimal SI (`600,000,000` bytes)**.

---

## Rust Cache Policy (`ADR 0009`)

- **Strictly non-destructive:** no hook, repository script, or AI agent ever deletes caches or build artifacts automatically.
- **Effective resolution:** `cargo metadata --no-deps --offline --format-version 1` resolves `target_directory` and `build_directory` for the current worktree (falling back explicitly with `PARCIAL` status when unavailable).
- **Local accumulated view with strict isolation:** `git worktree list --porcelain` aggregates only `<worktree>/{engine,laravel}/target` artifact directories of sibling worktrees on the same machine, never reading sibling source code, `.env`, `.cargo/config.local.toml`, or credentials. `CARGO_HOME/{registry,git}` and free disk space are reported separately as machine context.
- **Link safety and explicit statuses:** POSIX symlinks and Windows NTFS junctions/reparse points are never followed outside the authorized scope; hardlinks and overlapping roots are deduplicated; every measurement is explicitly tagged `COMPLETA`, `PARCIAL` (`>=`), or `INDISPONIVEL`.
- **Safe manual maintenance (preserving useful incremental cache):**
  - Inspect without deleting: `cargo clean --dry-run` or `python3 scripts/check-rust-cache.py --verbose`
  - Remove heavy profiles while keeping `debug/` and `incremental/`: `cargo clean --release` · `cargo clean --doc`
  - Clean only workspace crates while keeping compiled dependencies: `cargo clean --workspace` · `cargo clean -p <crate>`
  - Full manual clean only when needed: `cargo clean` (avoid if an external `build-dir` is still shared across worktrees)
- **Distinction from Cargo `>= 1.88` native GC:** the `cargo` binary performs native garbage collection only on the global `$CARGO_HOME/{registry,git}` cache (user-configurable via `cache.auto-clean-frequency`), separate from this project's ban on automatic cleanup by hooks, scripts, and agents.
- **Cross-OS compatibility (Windows, Linux, macOS):** implemented in Python 3 stdlib (zero external dependencies) with `python3` / `py -3` / `python` interpreter selection in `lefthook.yml`. Empirically validated on Linux (Debian 13) and covered by 16 synthetic tests (`python3 scripts/test_check_rust_cache.py`) covering Linux, macOS, and Windows semantics (NTFS junctions, distinct drives, `CARGO_HOME`).

### Kept exclusively in GitHub Actions

`cargo audit`, `cargo deny`, `laravel/` `cargo test` (ephemeral PostgreSQL), multi-stage Docker build, Hadolint, Trivy, CycloneDX SBOM, and GHCR release publishing.

---

## WSL, AGY, and OpenCode rules

- Always run `lefthook install`, `git commit`, and `git push` inside **WSL Debian** (avoid mixing Windows `git.exe` with WSL hooks).
- `no_tty: true` is enabled in `lefthook.yml` for deterministic, clean output in **AGY** and **OpenCode**.
- **Never use `--no-verify`**: on failure, fix the root cause and commit again.
