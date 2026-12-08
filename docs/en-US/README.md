> **Language:** [Français](../../README.md) · [Português (BR)](../pt-BR/README.md) · **English (US)** · [繁體中文](../zh-TW/README.md)

# La Rust Piano

*The elegance of code, the art of piano.*

**La Rust Piano** is an open-source musical assistant under the **MIT** license, designed to make learning piano accessible to everyone by combining software engineering, real-time performance, music education, and a touch of French elegance. Built as an independent, original implementation technically inspired by Synthesia, it combines **Laravel for Rust** for the web/API platform, a native **Rust** musical engine (`engine/`), **Docker** for reproducible packaging, and **Terraform** for decoupled Infrastructure as Code.

> **Note on architectural decisions:** the documents in [`research/synthesia/`](research/synthesia/00-index.md) and [`planning/`](planning/grill-002/00-summary.md) consolidate technical research (RECONs) and architectural proposals (Grill Sessions 001 and 002). Decisions formally approved by the Maintainer are recorded in [`.ai/adr/`](../../.ai/adr/0003-motor-musical-m0-r01.md); items `D3–D14` and the graphics technology for `D2` remain pending formal approval.

---

## Multilingual documentation

French (`fr-FR`) is the canonical language of the project, with full parity in Brazilian Portuguese and American English:

- **Français (canonical):** [`README.md` (root)](../../README.md) · [`docs/fr/README.md`](../fr/README.md) · [Git Hooks](../fr/guides/git-hooks.md) · [Calibration M0](../fr/benchmarks/m0-calibration.md) · [Recherche Synthesia](../fr/research/synthesia/00-index.md) · [Grill 001](../fr/planning/grill-001/00-summary.md) · [Grill 002](../fr/planning/grill-002/00-summary.md) · [ADR 0012 (Audio & Freeplay)](../fr/architecture/adr-0012-audio-freeplay.md) · [Terraform](../fr/infra/terraform.md)
- **Português (BR):** [`docs/pt-BR/README.md`](../pt-BR/README.md) · [Git Hooks](../pt-BR/guides/git-hooks.md) · [Calibração M0](../pt-BR/benchmarks/m0-calibration.md) · [Pesquisa Synthesia](../pt-BR/research/synthesia/00-index.md) · [Grill 001](../pt-BR/planning/grill-001/00-summary.md) · [Grill 002](../pt-BR/planning/grill-002/00-summary.md) · [ADR 0012 (Áudio & Freeplay)](../pt-BR/architecture/adr-0012-audio-freeplay.md) · [Terraform](../pt-BR/infra/terraform.md)
- **English (US):** **this document** · [Git Hooks](guides/git-hooks.md) · [M0 Calibration](benchmarks/m0-calibration.md) · [Synthesia Research](research/synthesia/00-index.md) · [Grill 001](planning/grill-001/00-summary.md) · [Grill 002](planning/grill-002/00-summary.md) · [ADR 0012 (Audio & Freeplay)](architecture/adr-0012-audio-freeplay.md) · [Terraform](infra/terraform.md)
- **繁體中文:** [`docs/zh-TW/README.md`](../zh-TW/README.md) · [ADR 0012（音訊與 Freeplay）](../zh-TW/architecture/adr-0012-audio-freeplay.md)

---

## Technical objectives

- Maintain a clean, reproducible, and auditable foundation, independent of the operating system (macOS, Windows, or Linux).
- The Maintainer favors Debian as a personal development environment.
- Run the web/API platform with **Laravel for Rust** (no PHP in the application runtime).
- Build the real-time musical engine incrementally in **native Rust** (`engine/`: `rp-core`, `rp-midi`), 100% testable headless.
- Isolate packaging and local execution via multi-stage **Docker** with a non-root container and minimal attack surface.
- Keep **Infrastructure as Code (Terraform)** logically separated in `infra/terraform/`, with independent pipelines.
- Preserve the research and planning base intact while keeping `_ref/` out of version control.

## Validated stack

| Component | Validated version | Source |
| --- | --- | --- |
| OS (WSL2) | Debian GNU/Linux 13 (trixie) | Local environment |
| Rust / Cargo | `rustc 1.100.1` / `cargo 1.100.1` (`rustup 1.29.3`) | Official (`rustup.rs`) |
| Musical engine (`engine/`) | Rust edition `2024` workspace (`rp-core`, `rp-midi` loopback, MSRV `1.99`, 0 external deps) | Own implementation (`ADR 0003`) |
| Laravel CLI | `0.5.1` | Official (`laravel/cli-releases`) |
| Laravel for Rust | `laravel-rust 0.2.0` (Rust edition `2024`, MSRV `1.99`) | Official (`crates.io` via `laravel new --rust`) |
| Scaffold frontend | Inertia v3 + React 19 + TypeScript + Tailwind CSS 4 + Vite Plus (`Node.js 26.13.1`) | Official Laravel Rust scaffold |
| Docker / Compose | Docker `29.10.1` / Docker Compose `v5.8.1` | Docker Desktop (Windows host) |
| Terraform | `1.17.3` (`linux_amd64`) | Official (`releases.hashicorp.com`) |

## Repository structure

```text
larust-piano/
├── LICENSE                     # Official MIT License
├── README.md                   # Main documentation (French — canonical)
├── compose.yaml                # Local orchestration (single service, no DB/cache/queues)
├── docs/
│   ├── fr/                     # Canonical French documentation
│   ├── pt-BR/                  # Brazilian Portuguese documentation (1:1 parity)
│   └── en-US/                  # American English documentation (1:1 parity)
├── engine/                     # Rust musical engine workspace (M0/R01: rp-core, rp-midi loopback)
├── infra/
│   └── terraform/              # Decoupled IaC (validated bootstrap, no cloud provider chosen)
├── laravel/                    # Laravel for Rust web/API platform + Inertia/React/Tailwind + Dockerfile
├── scripts/
│   └── check-docs-i18n.py      # Deterministic parity, language-selector, and relative-link verifier
├── .ai/                        # Single operational memory for agents and ADRs
└── .github/                    # Independent DevSecOps CI/CD workflows and Dependabot
```

## Development requirements

> **Truth FIRST — validated scope:** the project is designed to be independent of the operating system (macOS, Windows, or Linux). To date, the full toolchain has been empirically validated on **Linux (Debian 13 via WSL2 and Ubuntu on GitHub Actions)**; native execution on macOS or Windows (outside WSL) has not yet been empirically validated.

- **Rust** `>= 1.99` (`rustup`, `rustc`, `cargo`, `rustfmt`, `clippy`)
- **Linux C compiler/linker** (`build-essential` via `apt` or compatible user-space toolchain such as `zig cc`)
- **Laravel CLI** (`laravel` v0.5.1+ in `~/.laravel/bin`)
- **Node.js** `>= 22.18` / `>= 24.11` / `>= 26.0` (for Vite/Inertia asset builds)
- **Docker Desktop** with WSL Integration enabled for the `Debian` distro
- **Terraform** `>= 1.17.0, < 2.0.0`

## Running with Docker

1. Generate or configure `laravel/.env` from `laravel/.env.example` (untracked) with a valid `APP_KEY`:

```bash
cd laravel
cp -n .env.example .env
laravel key:generate
cd ..
```

2. Start the application with Docker Compose:

```bash
docker compose up -d --build
```

3. Verify status, logs, healthcheck, and HTTP endpoints:

```bash
docker compose ps
docker compose logs -f app
curl -fsS http://localhost:8000/up
curl -fsS http://localhost:8000/api/version
```

4. Check resource usage or stop the environment:

```bash
docker stats --no-stream larust-piano-app
docker compose down
```

> **Note (WSL without native Docker Desktop integration):** until the `Debian` distro is enabled in Docker Desktop Settings, the same commands work via `docker.exe compose ...`.

## Build, lint, and tests

### Musical engine (`engine/`)

```bash
cd engine
cargo fmt --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --locked
```

### Web platform (`laravel/`)

```bash
cd laravel

# Rust formatting and lint
cargo fmt --check
cargo clippy --all-targets -- -D warnings

# Build
cargo build

# Frontend checks and asset build
npm run types:check
npm run check
npm run build

# Local run (no external database; in-memory drivers)
SESSION_DRIVER=memory CACHE_STORE=memory QUEUE_CONNECTION=sync \
  laravel serve --host 127.0.0.1 --port 8000
```

### Framework integration tests (`laravel/`)

The official Laravel for Rust scaffold calls `.refresh_database()` in `laravel/src/testing.rs` (expecting an ephemeral PostgreSQL URL during `cargo test`). To run tests without adding permanent services to `compose.yaml`:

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

## Terraform validation (read-only / no provisioning)

```bash
cd infra/terraform
terraform fmt -check -recursive
terraform init -backend=false
terraform validate
```

> **Project rule:** `terraform apply` is never executed automatically and no cloud provider or remote state backend has been chosen unilaterally.

## Multilingual documentation validation

```bash
python3 scripts/check-docs-i18n.py
```

## Current limitations and pending items

- **Pending architectural decisions:** items `D3–D14` and the graphics technology for `D2` in [`planning/grill-002/09-maintainer-approval.md`](planning/grill-002/09-maintainer-approval.md) await formal Maintainer approval (audio synthesis, physical MIDI backend, persistence, cloud provider).
- **CI/CD and GHCR Releases:** independent workflows in `.github/workflows/` (`app-ci.yml`, `containers.yml`, `infra-terraform.yml`, `release.yml`) and `.github/dependabot.yml`; see [`.ai/adr/0002-devsecops-e-releases.md`](../../.ai/adr/0002-devsecops-e-releases.md). `v*.*.*` tags are created exclusively by the Maintainer.
- **Docker Desktop ↔ WSL Debian integration:** enable the `Debian` distro in Docker Desktop WSL Integration settings to invoke `docker` directly without `.exe`.
- **Native C toolchain on WSL Debian:** install `build-essential` (`gcc` + `libc6-dev`) when convenient to replace the `zig cc` user-space wrapper.

## License

**La Rust Piano** is free, open-source software distributed under the **MIT** license — see [`LICENSE`](../../LICENSE). Original licenses of upstream dependencies and components (such as `laravel/LICENSE.md`) are preserved in full.
