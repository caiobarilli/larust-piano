# Teto de Escopo

Teto: 60 linhas

Fundação de engenharia do **la Rust Piano** (plataforma web em Laravel for Rust + Docker + Terraform + DevSecOps).

## Dentro (aprovado)

- Plataforma web base em `laravel/` usando Laravel for Rust `0.2.0` + Inertia + React + TypeScript + Tailwind CSS (sem PHP).
- Landing page mínima do la Rust Piano + endpoints `/up` e `/api/version`.
- Empacotamento Docker multi-stage (`laravel/Dockerfile`), container não-root (`uid=10001`), `read_only`, `cap_drop: ALL`, `compose.yaml` com serviço único `app`.
- Bootstrap Terraform validado em `infra/terraform/` (somente leitura: `fmt`, `init -backend=false`, `validate`).
- Governança de agentes em `.ai/` + skills próprias expostas via `.agents/skills/`.
- Pipelines independentes (App CI, Containers/Trivy/SBOM, Infra Terraform, Release GHCR por tag manual) e Dependabot.

## Fora até aprovação explícita do Maintainer

- Qualquer funcionalidade musical (MIDI, áudio, síntese, renderização, falling notes, avaliação).
- Decisões arquiteturais D1–D14 (`docs/planning/grill-002/09-maintainer-approval.md`).
- Banco de dados permanente, Redis, filas ou serviços extras no `compose.yaml`.
- Provedor de nuvem, backend remoto Terraform ou execução de `terraform apply`.
- Criação de tags/releases ou publicação efetiva de imagens no GHCR.
- Instalação de skills externas sem aprovação individual do Maintainer.
- Laravel Boost (PHP) ou MCPs comunitários não verificados para Laravel Rust.
