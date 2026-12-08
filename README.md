> **Langue :** **Français** · [Português (BR)](docs/pt-BR/README.md) · [English (US)](docs/en-US/README.md) · [繁體中文](docs/zh-TW/README.md)

# La Rust Piano

*L'élégance du code, l'art du piano.*

**La Rust Piano** est un assistant musical open source sous licence **MIT**, conçu pour rendre l'apprentissage du piano accessible à tous, en alliant ingénierie logicielle, performance temps réel, pédagogie musicale et une touche d'élégance française. Implémentation propre et indépendante inspirée techniquement par Synthesia, le projet associe **Laravel for Rust** pour la plateforme web/API, un moteur musical natif en **Rust** (`engine/`), **Docker** pour l'empaquetage reproductible et **Terraform** pour une Infrastructure as Code découplée.

> **Note sur les décisions d'architecture :** les documents dans [`docs/fr/research/synthesia/`](docs/fr/research/synthesia/00-index.md) et [`docs/fr/planning/`](docs/fr/planning/grill-002/00-summary.md) consolident des études techniques (RECONs) et des propositions d'architecture (Grill Sessions 001 et 002). Les décisions effectivement approuvées par le Maintainer sont consignées dans [`.ai/adr/`](.ai/adr/0003-motor-musical-m0-r01.md) ; les points `D3–D14` ainsi que la technologie graphique de `D2` demeurent en attente d'approbation formelle.

---

## Documentation multilingue

Le français (`fr-FR`) est la langue canonique du projet, avec parité complète en portugais brésilien et en anglais américain :

- **Français (canonique) :** [`docs/fr/README.md`](docs/fr/README.md) · [Git Hooks](docs/fr/guides/git-hooks.md) · [Calibration M0](docs/fr/benchmarks/m0-calibration.md) · [Recherche Synthesia](docs/fr/research/synthesia/00-index.md) · [Grill 001](docs/fr/planning/grill-001/00-summary.md) · [Grill 002](docs/fr/planning/grill-002/00-summary.md) · [Terraform](docs/fr/infra/terraform.md)
- **Português (BR) :** [`docs/pt-BR/README.md`](docs/pt-BR/README.md) · [Git Hooks](docs/pt-BR/guides/git-hooks.md) · [Calibração M0](docs/pt-BR/benchmarks/m0-calibration.md) · [Pesquisa Synthesia](docs/pt-BR/research/synthesia/00-index.md) · [Grill 001](docs/pt-BR/planning/grill-001/00-summary.md) · [Grill 002](docs/pt-BR/planning/grill-002/00-summary.md) · [Terraform](docs/pt-BR/infra/terraform.md)
- **English (US) :** [`docs/en-US/README.md`](docs/en-US/README.md) · [Git Hooks](docs/en-US/guides/git-hooks.md) · [M0 Calibration](docs/en-US/benchmarks/m0-calibration.md) · [Synthesia Research](docs/en-US/research/synthesia/00-index.md) · [Grill 001](docs/en-US/planning/grill-001/00-summary.md) · [Grill 002](docs/en-US/planning/grill-002/00-summary.md) · [Terraform](docs/en-US/infra/terraform.md)

---

## Objectifs techniques

- Maintenir une fondation propre, reproductible et auditable, indépendante du système d'exploitation (macOS, Windows ou Linux).
- Le Maintainer privilégie Debian comme environnement personnel de développement.
- Exécuter la plateforme web/API avec **Laravel for Rust** (sans PHP dans le runtime de l'application).
- Construire le moteur musical temps réel de manière incrémentale en **Rust natif** (`engine/` : `rp-core`, `rp-midi`), 100 % testable en mode headless.
- Isoler l'empaquetage et l'exécution locale via **Docker** multi-stage avec conteneur non-root et surface minimale.
- Garder l'**Infrastructure as Code (Terraform)** logiquement séparée dans `infra/terraform/`, avec pipelines indépendants.
- Préserver intégralement les bases de recherche et de planification tout en maintenant `_ref/` hors du contrôle de version.

## Stack validée

| Composant | Version validée | Origine |
| --- | --- | --- |
| Système (WSL2) | Debian GNU/Linux 13 (trixie) | Environnement local |
| Rust / Cargo | `rustc 1.100.1` / `cargo 1.100.1` (`rustup 1.29.3`) | Officiel (`rustup.rs`) |
| Moteur musical (`engine/`) | Workspace Rust edition `2024` (`rp-core`, `rp-midi` loopback, MSRV `1.99`, 0 dépendance externe) | Implémentation propre (`ADR 0003`) |
| Laravel CLI | `0.5.1` | Officiel (`laravel/cli-releases`) |
| Laravel for Rust | `laravel-rust 0.2.0` (Rust edition `2024`, MSRV `1.99`) | Officiel (`crates.io` via `laravel new --rust`) |
| Frontend du scaffold | Inertia v3 + React 19 + TypeScript + Tailwind CSS 4 + Vite Plus (`Node.js 26.13.1`) | Scaffold officiel Laravel Rust |
| Docker / Compose | Docker `29.10.1` / Docker Compose `v5.8.1` | Docker Desktop (hôte Windows) |
| Terraform | `1.17.3` (`linux_amd64`) | Officiel (`releases.hashicorp.com`) |

## Structure du dépôt

```text
larust-piano/
├── LICENSE                     # Licence officielle MIT
├── README.md                   # Documentation principale (français — canonique)
├── compose.yaml                # Orchestration locale (service unique, sans DB/cache/files)
├── docs/
│   ├── fr/                     # Documentation canonique en français (index, infra, recherche, planification)
│   ├── pt-BR/                  # Documentation en portugais brésilien (parité 1:1)
│   └── en-US/                  # Documentation en anglais américain (parité 1:1)
├── engine/                     # Workspace Rust du moteur musical (M0/R01 : rp-core, rp-midi loopback)
├── infra/
│   └── terraform/              # IaC découplée (bootstrap validé, sans fournisseur cloud défini)
├── laravel/                    # Plateforme web/API Laravel for Rust + Inertia/React/Tailwind + Dockerfile
├── scripts/
│   └── check-docs-i18n.py      # Vérificateur déterministe de parité, sélecteurs et liens relatifs
├── .ai/                        # Mémoire opérationnelle unique des agents et ADRs
└── .github/                    # Workflows CI/CD DevSecOps indépendants et Dependabot
```

## Prérequis de développement

> **Vérité avant tout — périmètre validé :** l'objectif du projet est d'être indépendant du système d'exploitation (macOS, Windows ou Linux). À ce jour, la chaîne complète a été effectivement validée sous **Linux (Debian 13 via WSL2 et Ubuntu sur GitHub Actions)** ; l'exécution native sous macOS ou Windows (hors WSL) reste à valider empiriquement.

- **Rust** `>= 1.99` (`rustup`, `rustc`, `cargo`, `rustfmt`, `clippy`)
- **Compilateur/éditeur de liens C** sous Linux (`build-essential` via `apt` ou toolchain user-space compatible telle que `zig cc`)
- **Laravel CLI** (`laravel` v0.5.1+ dans `~/.laravel/bin`)
- **Node.js** `>= 22.18` / `>= 24.11` / `>= 26.0` (pour le build des assets Vite/Inertia)
- **Docker Desktop** avec intégration WSL activée pour la distribution `Debian`
- **Terraform** `>= 1.17.0, < 2.0.0`

## Exécution avec Docker

1. Générer ou configurer `laravel/.env` à partir de `laravel/.env.example` (non versionné) avec une `APP_KEY` valide :

```bash
cd laravel
cp -n .env.example .env
laravel key:generate
cd ..
```

2. Démarrer l'application avec Docker Compose :

```bash
docker compose up -d --build
```

3. Vérifier l'état, les journaux, le healthcheck et les réponses HTTP :

```bash
docker compose ps
docker compose logs -f app
curl -fsS http://localhost:8000/up
curl -fsS http://localhost:8000/api/version
```

4. Consulter la consommation de ressources ou arrêter l'environnement :

```bash
docker stats --no-stream larust-piano-app
docker compose down
```

> **Note (WSL sans intégration native active dans Docker Desktop) :** tant que l'intégration de la distribution `Debian` n'est pas activée dans Docker Desktop Settings, les mêmes commandes fonctionnent via `docker.exe compose ...`.

## Compilation, lint et tests

### Moteur musical (`engine/`)

```bash
cd engine
cargo fmt --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --locked
```

### Plateforme web (`laravel/`)

```bash
cd laravel

# Formatage et lint Rust
cargo fmt --check
cargo clippy --all-targets -- -D warnings

# Compilation
cargo build

# Vérification et build du frontend
npm run types:check
npm run check
npm run build

# Exécution locale (sans base externe ; pilotes en mémoire)
SESSION_DRIVER=memory CACHE_STORE=memory QUEUE_CONNECTION=sync \
  laravel serve --host 127.0.0.1 --port 8000
```

### Tests d'intégration du framework (`laravel/`)

Le scaffold officiel de Laravel for Rust utilise `.refresh_database()` dans `laravel/src/testing.rs` (nécessitant une URL PostgreSQL éphémère durant `cargo test`). Pour exécuter les tests sans ajouter de service permanent à `compose.yaml` :

```bash
docker run -d --rm --name larust-test-pg \
  -e POSTGRES_PASSWORD=testpass \
  -e POSTGRES_DB=laravel \
  -p 127.0.0.1:55432:5432 \
  postgres:18-alpine

cd laravel
DATABASE_URL="postgres://postgres:testpass@127.0.0.1:55432/laravel" cargo test

docker rm -f larust-test-pg
```

## Validation Terraform (lecture seule / sans provisionnement)

```bash
cd infra/terraform
terraform fmt -check -recursive
terraform init -backend=false
terraform validate
```

> **Règle du projet :** `terraform apply` n'est jamais exécuté automatiquement et aucun fournisseur cloud ni backend distant n'a été choisi unilatéralement.

## Validation de la documentation multilingue

```bash
python3 scripts/check-docs-i18n.py
```

## Limites et points en attente

- **Décisions d'architecture en attente :** les points `D3–D14` et la technologie graphique de `D2` dans [`docs/fr/planning/grill-002/09-maintainer-approval.md`](docs/fr/planning/grill-002/09-maintainer-approval.md) attendent l'approbation formelle du Maintainer (synthèse audio, backend MIDI physique, persistance, fournisseur cloud).
- **CI/CD et Releases GHCR :** workflows indépendants dans `.github/workflows/` (`app-ci.yml`, `containers.yml`, `infra-terraform.yml`, `release.yml`) et `.github/dependabot.yml` ; voir [`.ai/adr/0002-devsecops-e-releases.md`](.ai/adr/0002-devsecops-e-releases.md). Les tags `v*.*.*` sont créés exclusivement par le Maintainer.
- **Intégration Docker Desktop ↔ WSL Debian :** activer la distribution `Debian` dans Docker Desktop Settings pour utiliser `docker` directement sans `.exe`.
- **Toolchain C native sous WSL Debian :** installer `build-essential` (`gcc` + `libc6-dev`) lorsque souhaité pour remplacer le wrapper user-space `zig cc`.

## Licence

**La Rust Piano** est un logiciel libre distribué sous licence **MIT** — consulter [`LICENSE`](LICENSE). Les licences d'origine des dépendances et composants upstream (telles que `laravel/LICENSE.md`) sont intégralement préservées.
