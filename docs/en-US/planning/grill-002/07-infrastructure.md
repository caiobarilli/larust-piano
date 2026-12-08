> **Language:** [Français](../../../fr/planning/grill-002/07-infrastructure.md) · [Português (BR)](../../../pt-BR/planning/grill-002/07-infrastructure.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-002/07-infrastructure.md)

# GRILL 002 — Infrastructure & CI/CD (Terraform, Independent Pipelines)

Premises: public portfolio; simplicity; independent pipelines for application and infrastructure; separate Terraform.

## Repositories/Pipelines
1. **Application repository (La Rust Piano)** — "app" pipeline: lint/clippy/fmt → unit+integration tests (headless CI: fake clock, loopback, null synth) → Windows build (pin versions: midir 0.11.2, cpal 0.18.2, egui 0.38, FluidSynth 2.4.8) → artifact (binary + FluidSynth.dll + bundled SF2) → manual release tag.
2. **Laravel platform repository** — "web" pipeline: composer test/pest → Docker image build → deploy.
3. **Infrastructure repository (Terraform)** — "infra" pipeline: fmt/validate/plan → manual apply (never automatic); remote state; NO infra changes via the app pipeline.
- Independence rule: the app pipeline NEVER provisions infrastructure; the infra pipeline NEVER publishes an app artifact.

## Environment (minimum for a portfolio)
- Windows dev machine (Maintainer) = physical bench (M0–M4 benchmarks).
- Laravel platform hosting: 1 simple host/instance (Docker Compose) provisioned by Terraform — managed SQL database or on-host; backups.
- CI: standard hosted runner (GitHub Actions/Azure — Maintainer choice XXX); no self-hosted runners in v1.
- Docker 4/6 GB: used as a load-benchmark limiter (bench B), not as the desktop app environment (the desktop app runs on real Windows — no audio/MIDI in containers).

## Infrastructure Security
- Secrets in the CI secret store, never in the repo; restricted access to Terraform state; HTTPS on the single public endpoint (web platform); no embedded credentials in the app (Laravel access is public read + idempotent POST — profile authentication: XXX if the Maintainer wants accounts).

## What NOT to Do in v1
- CDN, autoscaling, multiple environments (staging), paid observability — a portfolio does not need them; app telemetry: no.
