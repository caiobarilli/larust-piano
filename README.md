> **Langue :** **Français** · [Português (BR)](docs/pt-BR/README.md) · [English (US)](docs/en-US/README.md) · [繁體中文](docs/zh-TW/README.md)

# La Rust Piano

*L'élégance du code, l'art du piano.*

**La Rust Piano** est un assistant musical open source sous licence **MIT**, conçu pour rendre l'apprentissage du piano accessible à tous, en alliant ingénierie logicielle, performance temps réel, pédagogie musicale et une touche d'élégance française. Implémentation propre et indépendante inspirée techniquement par Synthesia, le projet associe **Laravel for Rust** pour la plateforme web/API, un moteur musical natif en **Rust** (`engine/`), **Docker** pour l'empaquetage reproductible et **Terraform** pour une Infrastructure as Code découplée.

> **Note sur les décisions d'architecture :** les documents dans [`docs/fr/research/synthesia/`](docs/fr/research/synthesia/00-index.md) et [`docs/fr/planning/`](docs/fr/planning/grill-002/00-summary.md) consolident les recherches initiales (RECONs) et sessions d'architecture. Les décisions officiellement approuvées par le Maintainer résident dans [`.ai/adr/`](.ai/adr/0012-robustesse-moteur-audio-et-freeplay-grill-005.md) (`ADR 0001` à `ADR 0013`).

---

## État actuel du projet et prochains incréments

- **Jalons livrés :**
  - **M0 (R01–R02) :** fondation `engine/` (`rp-core`, `rp-midi` loopback et `MidirBackend`), calibration MIDI physique sur Windows natif (AKAI MPK Mini Mk II, 0 déchet, timer p99 = 2 487 µs ; `ADR 0003`, `ADR 0005`).
  - **M1 (R03–R04) :** `rp-render` (`egui`/`eframe` + `wgpu`), clavier Freeplay 88 touches validé sur Windows natif (`ADR 0006`).
  - **M2 (R05–R06, PR #36) :** contrat `SynthEngine`, anneau SPSC wait-free 100 % sûr (`ADR 0008`), synthèse SoundFont 2 (`rustysynth 1.3.8`), validateur SF2 défensif + manifeste SHA-256 (`sha2`), sortie audio `cpal 0.17.3` et sélection multi-périphériques (`ADR 0011`).
  - **Plateforme web (`laravel/`) :** fondation du catalogue musical en lecture seule (`ADR 0010`), Docker multi-stage non-root et IaC Terraform validée en lecture seule.
  - **GRILL 005 & [ADR 0012](.ai/adr/0012-robustesse-moteur-audio-et-freeplay-grill-005.md) (approuvé) :** audit complet du moteur audio temps réel et de Freeplay confronté à [`georgi/dsp-for-vibecoders`](https://github.com/georgi/dsp-for-vibecoders) (2 tours adversariaux *Fourier* & *Pascal*), motivé par le premier essai pratique sur Windows natif (AKAI MPK Mini en développement ; Casio 88 touches réservé à la validation finale).
- **Prochains incréments (`ADR 0012`, chacun soumis à autorisation individuelle du Maintainer) :**
  1. **Incrément 1 (clôturé — PR #38, baseline consolidée) :** instrumentation wait-free (`AudioTelemetry`, 0 alloc `dhat`, `116,7 ns/cb`), gain staging headless complet pour `FluidR3_GM.sf2` (Debian) et `MuseScore_General.sf2` (Windows natif, silence 10 s `0,082x`, `0` NaN/Inf/subnormal) ; mesures physiques live WASAPI et vélocité AKAI MPK Mini conservées comme pendantes dans [`.ai/benchmarks/adr-0012-inc1-baseline.md`](.ai/benchmarks/adr-0012-inc1-baseline.md).
  2. **Incrément 2 (livré — PR #39 mergeado `492528f`) :** Freeplay indépendant sans MIDI + bouton Refresh + résolution sidecar SF2, chemin direct `MidirDirectInput` -> `SpscProducer` (suppression du polling `500 us` et du `mpsc` audio), double anneau SPSC (`BIT_MIDI | BIT_MOUSE`), interaction souris (`KeyboardLayout::hit_test`, vélocité verticale Y, glissando, `NoteOff` garanti), retour visuel accessible via `PianoState`, repeint orienté événements, `SPSC_CAPACITY = 2048`, fallback audio sans perte de consommateurs, `switch_midi_port` non bloquant (`AllNotesOff` + `recovery_epoch`), fast-path atomique `EngineSwapSlots` et sub-blocking multicanal.
  3. **Incrément 3 (livré — PR #41 mergeado `65ab4b5`) :** `MasterGain` réglable (`-48..+24 dB`, lissage exponentiel par échantillon `tau = 15 ms`, zéro *zipper noise*), metering pic/clipping atomique (`AtomicU32`/`AtomicU64`), `VelocityCurve` (`Neutral` identité stricte par défaut, `MiniKeys` sélectionnable monotone non décroissante) + plancher opt-in séparé (`Min Vel`) synchronisé audio/`PianoState`, harnais *anti-Goodhart* (blocs premiers, slew-rate, `dhat` 0 alloc) et outils d'inspection `--inspect-preset0` / `--eval-limiter`. Décisions Maintainer : limiteur maintenu désactivé ; SoundFont par défaut conservé.
  4. **Incrément 4 (en cours — volet automatisé prêt, validation physique Windows & Casio 88 touches pendantes) :** benchmark comparatif `--bench-inc4` (`N = 1 000` callbacks, empreinte mémoire/RSS, monotonicité Preset `0:0`, headroom `MasterGain`) exécuté sur `FluidR3_GM.sf2` (`141,5 MiB`, `0` inversion, `p99 = 195,63 us`, `1,54 %` CPU, `0/1000` deadline misses) face à `MuseScore_General.sf2` ; rapport dans [`.ai/benchmarks/adr-0012-inc4-validation.md`](.ai/benchmarks/adr-0012-inc4-validation.md). Validation bare metal Windows (audition comparative, latence physique, Casio 88 touches) pendante.
  - *M3/R07 demeure non démarré jusqu'à décision expresse du Maintainer.*

---

## Documentation multilingue et gouvernance documentaire

Le français (`fr-FR`) est la langue canonique du projet. La documentation publique existante dispose d'une parité 1:1 en quatre langues (`fr`, `pt-BR`, `en-US`, `zh-TW`), accessible via le sélecteur en tête de ce fichier. Conformément à l'[**ADR 0013**](.ai/adr/0013-gouvernance-documentaire-et-i18n-differee.md), durant le développement actif les nouveaux ADRs opérationnels sont maintenus en français dans `.ai/adr/` (avec mise à jour continue de ce `README.md` et de [`.ai/fila.md`](.ai/fila.md)), tandis que la consolidation finale de la documentation publique multilingue est différée à l'étape finale du projet sans désactiver `scripts/check-docs-i18n.py`.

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
| Moteur musical (`engine/`) | Workspace Rust edition `2024` (`rp-core`, `rp-midi`, `rp-render`, `rp-synth`, MSRV `1.99`, `unsafe_code = "forbid"`, `rustysynth 1.3.8`, `cpal 0.17.3`, `eframe 0.33.3`) | Implémentation propre (`ADR 0003`–`ADR 0012`) |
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
│   ├── fr/                     # Documentation publique canonique en français
│   ├── pt-BR/                  # Documentation en portugais brésilien (parité 1:1)
│   ├── en-US/                  # Documentation en anglais américain (parité 1:1)
│   └── zh-TW/                  # Documentation en chinois traditionnel (parité 1:1)
├── engine/                     # Workspace Rust du moteur musical (rp-core, rp-midi, rp-render, rp-synth)
├── infra/
│   └── terraform/              # IaC découplée (bootstrap validé, sans fournisseur cloud défini)
├── laravel/                    # Plateforme web/API Laravel for Rust + Inertia/React/Tailwind + Dockerfile
├── scripts/
│   └── check-docs-i18n.py      # Vérificateur déterministe de parité, sélecteurs et liens relatifs
├── .ai/                        # Mémoire opérationnelle unique des agents et ADRs
└── .github/                    # Workflows CI/CD DevSecOps indépendants et Dependabot
```

## Prérequis de développement

> **Vérité avant tout — périmètre validé :** la chaîne complète CI/dev est validée sous **Linux (Debian 13 via WSL2 et Ubuntu sur GitHub Actions)** ; la calibration MIDI physique (M0/R02) et le rendu visuel Freeplay (M1) ont été validés sur **Windows natif**. La synthèse sonore a **fonctionné techniquement** sur Windows natif (AKAI MPK Mini + MuseScore General SF2), mais **l'expérience musicalement utilisable n'est pas encore approuvée par le Maintainer** en raison des problèmes de latence, de volume et de sensibilité (*velocity*). La mesure physique complète de latence et la validation finale (y compris sur Casio 88 touches) relèvent des Incréments 1 à 4 de l'[ADR 0012](.ai/adr/0012-robustesse-moteur-audio-et-freeplay-grill-005.md) ; l'exécution native macOS reste à valider sur matériel physique.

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

- **Exécution incrémentale GRILL 005 (`ADR 0012`) :** les Incréments 1 (PR #38), 2 (PR #39) et 3 (PR #41) sont livrés ; le volet automatisé de l'Incrément 4 est prêt ([`.ai/benchmarks/adr-0012-inc4-validation.md`](.ai/benchmarks/adr-0012-inc4-validation.md)), en attente de l'audition comparative et de la validation physique finale sur Windows natif (Casio 88 touches).
- **Consolidation documentaire multilingue (`ADR 0013`) :** la mise à jour synchronisée de la documentation publique (`docs/{fr,pt-BR,en-US,zh-TW}/`) est différée à l'étape finale du projet et suivie dans [`.ai/fila.md`](.ai/fila.md).
- **CI/CD et Releases GHCR :** workflows indépendants dans `.github/workflows/` (`app-ci.yml`, `containers.yml`, `infra-terraform.yml`, `release.yml`) et `.github/dependabot.yml` ; voir [`.ai/adr/0002-devsecops-e-releases.md`](.ai/adr/0002-devsecops-e-releases.md). Les tags `v*.*.*` sont créés exclusivement par le Maintainer.
- **Intégration Docker Desktop ↔ WSL Debian :** activer la distribution `Debian` dans Docker Desktop Settings pour utiliser `docker` directement sans `.exe`.
- **Toolchain C native sous WSL Debian :** installer `build-essential` (`gcc` + `libc6-dev`) lorsque souhaité pour remplacer le wrapper user-space `zig cc`.

## Licence

**La Rust Piano** est un logiciel libre distribué sous licence **MIT** — consulter [`LICENSE`](LICENSE). Les licences d'origine des dépendances et composants upstream (telles que `laravel/LICENSE.md`) sont intégralement préservées.
