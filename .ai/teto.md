# Teto de Escopo

Teto: 60 linhas

Fundação de engenharia e Marco **M0 (R01–R02)** do **La Rust Piano** (Laravel for Rust + motor Rust `engine/` + Docker + Terraform + DevSecOps).

## Dentro (aprovado)

- Plataforma web base em `laravel/` usando Laravel for Rust `0.2.0` + Inertia + React + TypeScript + Tailwind CSS (sem PHP).
- Landing page mínima do la Rust Piano + endpoints `/up` e `/api/version`.
- Empacotamento Docker multi-stage (`laravel/Dockerfile`), container não-root (`uid=10001`), `read_only`, `cap_drop: ALL`, `compose.yaml` com serviço único `app`.
- Bootstrap Terraform validado em `infra/terraform/` (somente leitura: `fmt`, `init -backend=false`, `validate`).
- Governança de agentes em `.ai/` + skills próprias expostas via `.agents/skills/`.
- Pipelines independentes (App CI incluindo `engine/`, Containers/Trivy/SBOM, Infra Terraform, Release GHCR por tag manual) e Dependabot.
- **M0/R01 (`ADR 0003`):** workspace Rust `engine/` com `rp-core` (`MidiEvent`, estado de notas/acordes/pedais, `trait Clock`, `MonotonicClock`, `FakeClock`) e `rp-midi` (`trait MidiBackend`, backend `loopback` determinístico).
- **M0/R02 (`ADR 0005`):** `MidirBackend` multiplataforma atrás de feature opcional `physical-midi` (`midir 0.11.2`, MIT), fila bounded com contadores (`received`/`dropped`/`ignored`), CLI `rp-midi-probe`, matriz CI Linux/Windows/macOS e relatório de calibração M0.

## Fora até aprovação explícita do Maintainer

- **R03+ (M1–M5):** teclado visual/UI gráfica, áudio/síntese, falling notes, avaliação e persistência web.
- Decisões arquiteturais ainda pendentes: **D3, D7–D9, D11–D12**, tecnologia gráfica de **D2** e pendência de abstração segura de **D13** (`docs/fr/planning/grill-002/09-maintainer-approval.md`).
- Banco de dados permanente, Redis, filas ou serviços extras no `compose.yaml`.
- Provedor de nuvem, backend remoto Terraform ou execução de `terraform apply`.
- Criação de tags/releases ou publicação efetiva de imagens no GHCR.
- Instalação de skills externas sem aprovação individual do Maintainer.
- Laravel Boost (PHP) ou MCPs comunitários não verificados para Laravel Rust.
