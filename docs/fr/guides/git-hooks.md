> **Langue :** **Français** · [Português (BR)](../../pt-BR/guides/git-hooks.md) · [English (US)](../../en-US/guides/git-hooks.md)

# Protection locale du développement — Git Hooks (Lefthook + Gitleaks)

**La Rust Piano** utilise **Lefthook** (licence MIT) et **Gitleaks** (licence MIT) comme garde-fous locaux avant `git commit` et `git push`. Ces hooks complètent les pipelines GitHub Actions sans jamais se substituer à leurs gates obligatoires (`ADR 0002`, `ADR 0004`).

---

## Versions validées

| Outil | Version fixée | Licence | Emplacement recommandé (Linux / WSL) |
| --- | --- | --- | --- |
| **Lefthook** | `2.3.1` (`min_version: 2.3.1`) | MIT | `~/.local/bin/lefthook` |
| **Gitleaks** | `8.30.1` | MIT | `~/.local/bin/gitleaks` |

---

## Installation (Linux `x86_64` — validé sous Debian/WSL2, sans `sudo`, avec SHA256)

> Lefthook et Gitleaks fournissent également des binaires officiels pour macOS et Windows (non encore validés empiriquement sur ce dépôt).

1. Installer **Lefthook `v2.3.1`** :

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

2. Installer **Gitleaks `v8.30.1`** :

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

3. Activer les hooks dans le dépôt :

```bash
lefthook install
```

---

## Fonctionnement

### `pre-commit` (mode strictement *check-only*, préserve `git add -p`)

Aucune commande ne réécrit automatiquement les fichiers du disque : les vérifications Rust, Terraform, `.ai/` et Gitleaks inspectent **exactement le contenu staged dans l'index Git** (`git show ":$f"` / `gitleaks protect --staged`).

| Job | Déclencheur | Vérification |
| --- | --- | --- |
| `secrets-gitleaks` | Toujours | `gitleaks protect --staged --redact --no-banner` |
| `rust-fmt-staged` | `{engine,laravel}/**/*.rs` | `scripts/check-staged-fmt.sh rust` (`rustfmt --edition 2024 --check`) |
| `terraform-fmt-staged` | `infra/terraform/**/*.tf` | `scripts/check-staged-fmt.sh terraform` (`terraform fmt -check -`) |
| `frontend-check` | `laravel/resources/**/*.{ts,tsx,js,jsx,css}` | `npm --prefix laravel run check` (`vp check`) |
| `ai-governance` | `.ai/**`, `.agents/**`, `scripts/check-ai-governance.sh` | `scripts/check-ai-governance.sh --staged` |
| `docs-i18n` | `docs/**`, `README.md`, `infra/terraform/README.md`, `scripts/check-docs-i18n.py` | `python3 scripts/check-docs-i18n.py` |

### `pre-push` (sélectif par zone modifiée)

- `engine/**` : `cargo clippy --workspace --all-targets --locked -- -D warnings` + `cargo test --workspace --locked`
- `laravel/{Cargo.toml,Cargo.lock,src/**,tests/**}` : `cargo clippy --all-targets --locked -- -D warnings`
- `laravel/{package.json,package-lock.json,tsconfig.json,resources/**}` : `npm --prefix laravel run types:check`
- `infra/terraform/**/*.tf` : `terraform -chdir=infra/terraform fmt -check -recursive`
- `.ai/**` et `docs/**` : `scripts/check-ai-governance.sh` et `python3 scripts/check-docs-i18n.py`

### Ce qui reste exclusivement dans GitHub Actions

`cargo audit`, `cargo deny`, `cargo test` de `laravel/` (PostgreSQL éphémère), build Docker multi-stage, Hadolint, Trivy, SBOM CycloneDX et publication GHCR.

---

## Règles WSL, AGY et OpenCode

- Toujours exécuter `lefthook install`, `git commit` et `git push` dans **WSL Debian** (ne pas mélanger `git.exe` Windows avec les hooks WSL).
- `no_tty: true` est activé dans `lefthook.yml` pour garantir une sortie déterministe et lisible par **AGY** et **OpenCode**.
- **Ne jamais utiliser `--no-verify`** : en cas d'échec, corriger la cause racine puis recommiter.
