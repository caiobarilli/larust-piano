# Teto de Escopo

Teto: 60 linhas

Fundação de engenharia, Marco **M0 (R01–R02)** e diretrizes arquiteturais aprovadas da **GRILL 003** (`ADR 0006`, `ADR 0007`) do **La Rust Piano**.

## Dentro (aprovado)

- Plataforma web base em `laravel/` usando Laravel for Rust `0.2.0` + Inertia + React + TypeScript + Tailwind CSS (sem PHP).
- Landing page mínima do la Rust Piano + endpoints `/up` e `/api/version`.
- Empacotamento Docker multi-stage (`laravel/Dockerfile`), container não-root (`uid=10001`), `read_only`, `cap_drop: ALL`, `compose.yaml` com serviço único `app`.
- Bootstrap Terraform validado em `infra/terraform/` (somente leitura: `fmt`, `init -backend=false`, `validate`).
- Governança de agentes em `.ai/` + skills próprias expostas via `.agents/skills/`.
- Pipelines independentes (App CI incluindo `engine/`, Containers/Trivy/SBOM, Infra Terraform, Release GHCR por tag manual) e Dependabot.
- **M0/R01 (`ADR 0003`):** workspace Rust `engine/` com `rp-core` (`MidiEvent`, estado de notas/acordes/pedais, `trait Clock`, `MonotonicClock`, `FakeClock`) e `rp-midi` (`trait MidiBackend`, backend `loopback` determinístico).
- **M0/R02 (`ADR 0005`):** `MidirBackend` multiplataforma atrás de feature opcional `physical-midi` (`midir 0.11.2`, MIT), fila bounded com contadores (`received`/`dropped`/`ignored`), CLI `rp-midi-probe`, matriz CI Linux/Windows/macOS e relatório de calibração M0.
- **Deliberações GRILL 003 (`ADR 0006`, `ADR 0007`):** diretrizes `DEC-01` a `DEC-11` registradas e roadmap revisado M0–M5 aprovado para orientar o spike de M1 após a calibração física M0/R02.

## Fora até início explícito de cada marco

- **M1–M5 (código funcional):** implementação de UI (`egui`, após spike de 2 dias `DEC-01`), síntese (`DEC-02`), falling notes, avaliação e persistência SQLite WAL (`DEC-04`).
- **Identidade visual (`DEC-11`):** mantida estritamente em aberto até rodada dedicada de Design.
- **Fase 2 (M6+):** `Recital`, `MusicXML`, MIDI-out/Key Lights (`D8`), `SysEx`, `BankSelect`, gravador `.mid`, padrões de bateria, gráficos avançados, WCAG AAA e mobile.
- Banco de dados permanente, Redis, filas ou serviços extras no `compose.yaml`.
- Provedor de nuvem, backend remoto Terraform ou execução de `terraform apply`.
- Criação de tags/releases ou publicação efetiva de imagens no GHCR.
- Instalação de skills externas sem aprovação individual do Maintainer.
