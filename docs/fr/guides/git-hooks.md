> **Langue :** **Français** · [Português (BR)](../../pt-BR/guides/git-hooks.md) · [English (US)](../../en-US/guides/git-hooks.md) · [繁體中文](../../zh-TW/guides/git-hooks.md)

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

### `pre-push` (sélectif par zone modifiée + veille cache Rust)

- `engine/**` : `cargo clippy --workspace --all-targets --locked -- -D warnings` + `cargo test --workspace --locked`
- `laravel/{Cargo.toml,Cargo.lock,src/**,tests/**}` : `cargo clippy --all-targets --locked -- -D warnings`
- `laravel/{package.json,package-lock.json,tsconfig.json,resources/**}` : `npm --prefix laravel run types:check`
- `infra/terraform/**/*.tf` : `terraform -chdir=infra/terraform fmt -check -recursive`
- `.ai/**` et `docs/**` : `scripts/check-ai-governance.sh` et `python3 scripts/check-docs-i18n.py`
- **Toujours (`rust-cache-advisory`, `ADR 0009`) :** `scripts/check-rust-cache.py` — alerte informative et **non bloquante** (`exit 0` garanti, même en cas d'erreur interne ou d'absence de Python 3) lorsque les artefacts compilés du worktree courant dépassent **`600 MB` décimaux SI (`600 000 000` octets)**.

---

## Politique de cache Rust (`ADR 0009`)

- **Strictement non destructif :** aucun hook, script du dépôt ni agent IA ne supprime automatiquement de caches ou d'artefacts.
- **Résolution fiable :** `cargo metadata --no-deps --offline --format-version 1` résout `target_directory` et `build_directory` du worktree courant (avec fallback explicite `PARCIAL` si indisponible).
- **Vue cumulée locale respectant l'isolation :** `git worktree list --porcelain` additionne uniquement les répertoires `<worktree>/{engine,laravel}/target` des worktrees frères sur la même machine, sans jamais lire le code source, `.env`, `.cargo/config.local.toml` ni les identifiants d'autrui. `CARGO_HOME/{registry,git}` et l'espace disque libre sont affichés séparément comme contexte machine.
- **Sécurité des liens et états explicites :** les symlinks POSIX et junctions/reparse points NTFS (Windows) ne sont jamais suivis hors du périmètre autorisé ; les hardlinks et racines chevauchantes sont dédupliqués ; toute mesure est étiquetée `COMPLETA`, `PARCIAL` (`>=`) ou `INDISPONIVEL`.
- **Maintenance manuelle sûre (préservant le cache incrémental utile) :**
  - Inspecter sans supprimer : `cargo clean --dry-run` ou `python3 scripts/check-rust-cache.py --verbose`
  - Retirer les profils lourds en gardant `debug/` et `incremental/` : `cargo clean --release` · `cargo clean --doc`
  - Nettoyer uniquement les crates internes en conservant les dépendances compilées : `cargo clean --workspace` · `cargo clean -p <crate>`
  - Nettoyage complet manuel uniquement si nécessaire : `cargo clean` (éviter si un `build-dir` externe est encore partagé entre worktrees)
- **Distinction avec le GC natif de Cargo `>= 1.88` :** le binaire `cargo` applique un ramasse-miettes natif uniquement sur le cache global `$CARGO_HOME/{registry,git}` (configurable par l'utilisateur via `cache.auto-clean-frequency`), indépendamment de notre interdiction de nettoyage automatique par hooks, scripts et agents.
- **Compatibilité multi-OS (Windows, Linux, macOS) :** implémenté en Python 3 stdlib (zéro dépendance externe) avec sélection d'interpréteur `python3` / `py -3` / `python` dans `lefthook.yml`. Validé empiriquement sous Linux (Debian 13) et couvert par 16 tests synthétiques (`python3 scripts/test_check_rust_cache.py`) simulant Linux, macOS et Windows (junctions NTFS, disques distincts, `CARGO_HOME`).

### Ce qui reste exclusivement dans GitHub Actions

`cargo audit`, `cargo deny`, `cargo test` de `laravel/` (PostgreSQL éphémère), build Docker multi-stage, Hadolint, Trivy, SBOM CycloneDX et publication GHCR.

---

## Règles WSL, AGY et OpenCode

- Toujours exécuter `lefthook install`, `git commit` et `git push` dans **WSL Debian** (ne pas mélanger `git.exe` Windows avec les hooks WSL).
- `no_tty: true` est activé dans `lefthook.yml` pour garantir une sortie déterministe et lisible par **AGY** et **OpenCode**.
- **Ne jamais utiliser `--no-verify`** : en cas d'échec, corriger la cause racine puis recommiter.
