> **Idioma:** [Français](../../README.md) · **Português (BR)** · [English (US)](../en-US/README.md) · [繁體中文](../zh-TW/README.md)

# La Rust Piano

*A elegância do código, a arte do piano.*

**La Rust Piano** é um assistente musical open source sob a licença **MIT**, concebido para tornar o aprendizado de piano acessível a todos, combinando engenharia de software, performance em tempo real, educação musical e um toque de elegância francesa. Construído como implementação própria e independente inspirada tecnicamente no Synthesia, combina **Laravel for Rust** para a plataforma web/API, um motor musical nativo em **Rust** (`engine/`), **Docker** para empacotamento reproduzível e **Terraform** para Infraestrutura como Código desacoplada.

> **Nota sobre decisões arquiteturais:** os documentos em [`research/synthesia/`](research/synthesia/00-index.md) e [`planning/`](planning/grill-002/00-summary.md) consolidam pesquisas técnicas (RECONs) e propostas de arquitetura (Grill Sessions 001 e 002). As decisões efetivamente aprovadas pelo Maintainer ficam registradas em [`.ai/adr/`](../../.ai/adr/0003-motor-musical-m0-r01.md); os itens `D3–D14` e a tecnologia gráfica de `D2` aguardam aprovação formal.

---

## Documentação multilíngue

O francês (`fr-FR`) é o idioma canônico do projeto, com paridade completa em português brasileiro e inglês americano:

- **Français (canônico):** [`README.md` (raiz)](../../README.md) · [`docs/fr/README.md`](../fr/README.md) · [Git Hooks](../fr/guides/git-hooks.md) · [Calibration M0](../fr/benchmarks/m0-calibration.md) · [Recherche Synthesia](../fr/research/synthesia/00-index.md) · [Grill 001](../fr/planning/grill-001/00-summary.md) · [Grill 002](../fr/planning/grill-002/00-summary.md) · [ADR 0012 (Audio & Freeplay)](../fr/architecture/adr-0012-audio-freeplay.md) · [Terraform](../fr/infra/terraform.md)
- **Português (BR):** **este documento** · [Git Hooks](guides/git-hooks.md) · [Calibração M0](benchmarks/m0-calibration.md) · [Pesquisa Synthesia](research/synthesia/00-index.md) · [Grill 001](planning/grill-001/00-summary.md) · [Grill 002](planning/grill-002/00-summary.md) · [ADR 0012 (Áudio & Freeplay)](architecture/adr-0012-audio-freeplay.md) · [Terraform](infra/terraform.md)
- **English (US):** [`docs/en-US/README.md`](../en-US/README.md) · [Git Hooks](../en-US/guides/git-hooks.md) · [M0 Calibration](../en-US/benchmarks/m0-calibration.md) · [Synthesia Research](../en-US/research/synthesia/00-index.md) · [Grill 001](../en-US/planning/grill-001/00-summary.md) · [Grill 002](../en-US/planning/grill-002/00-summary.md) · [ADR 0012 (Audio & Freeplay)](../en-US/architecture/adr-0012-audio-freeplay.md) · [Terraform](../en-US/infra/terraform.md)
- **繁體中文:** [`docs/zh-TW/README.md`](../zh-TW/README.md) · [ADR 0012（音訊與 Freeplay）](../zh-TW/architecture/adr-0012-audio-freeplay.md)

---

## Objetivos técnicos

- Manter uma fundação limpa, reproduzível e auditável, independente do sistema operacional (macOS, Windows ou Linux).
- O Maintainer privilegia Debian como ambiente pessoal de desenvolvimento.
- Executar a plataforma web/API com **Laravel for Rust** (sem PHP no runtime da aplicação).
- Construir o motor musical em tempo real de forma incremental em **Rust nativo** (`engine/`: `rp-core`, `rp-midi`), 100% testável em modo headless.
- Isolar empacotamento e execução local via **Docker** multi-stage com container não-root e superfície mínima.
- Manter a **Infraestrutura como Código (Terraform)** logicamente separada em `infra/terraform/`, com pipelines independentes.
- Preservar integralmente a base de pesquisa e planejamento, mantendo `_ref/` fora do controle de versão.

## Stack validada

| Componente | Versão validada | Origem |
| --- | --- | --- |
| Sistema (WSL2) | Debian GNU/Linux 13 (trixie) | Ambiente local |
| Rust / Cargo | `rustc 1.100.1` / `cargo 1.100.1` (`rustup 1.29.3`) | Oficial (`rustup.rs`) |
| Motor musical (`engine/`) | Workspace Rust edition `2024` (`rp-core`, `rp-midi` loopback, MSRV `1.99`, 0 dependências externas) | Implementação própria (`ADR 0003`) |
| Laravel CLI | `0.5.1` | Oficial (`laravel/cli-releases`) |
| Laravel for Rust | `laravel-rust 0.2.0` (Rust edition `2024`, MSRV `1.99`) | Oficial (`crates.io` via `laravel new --rust`) |
| Frontend do scaffold | Inertia v3 + React 19 + TypeScript + Tailwind CSS 4 + Vite Plus (`Node.js 26.13.1`) | Scaffold oficial Laravel Rust |
| Docker / Compose | Docker `29.10.1` / Docker Compose `v5.8.1` | Docker Desktop (host Windows) |
| Terraform | `1.17.3` (`linux_amd64`) | Oficial (`releases.hashicorp.com`) |

## Estrutura do repositório

```text
larust-piano/
├── LICENSE                     # Licença oficial MIT
├── README.md                   # Documentação principal (francês — canônico)
├── compose.yaml                # Orquestração local (serviço único, sem DB/cache/filas)
├── docs/
│   ├── fr/                     # Documentação canônica em francês
│   ├── pt-BR/                  # Documentação em português brasileiro (paridade 1:1)
│   └── en-US/                  # Documentação em inglês americano (paridade 1:1)
├── engine/                     # Workspace Rust do motor musical (M0/R01: rp-core, rp-midi loopback)
├── infra/
│   └── terraform/              # IaC desacoplada (bootstrap validado, sem provedor definido)
├── laravel/                    # Plataforma web/API Laravel for Rust + Inertia/React/Tailwind + Dockerfile
├── scripts/
│   └── check-docs-i18n.py      # Verificador determinístico de paridade, seletores e links relativos
├── .ai/                        # Memória operacional única dos agentes e ADRs
└── .github/                    # Workflows CI/CD DevSecOps independentes e Dependabot
```

## Requisitos de desenvolvimento

> **Verdade FIRST — escopo validado:** o objetivo do projeto é ser independente do sistema operacional (macOS, Windows ou Linux). Até o momento, o ambiente completo foi efetivamente validado em **Linux (Debian 13 via WSL2 e Ubuntu no GitHub Actions)**; a execução nativa em macOS ou Windows (fora do WSL) ainda não foi validada empiricamente.

- **Rust** `>= 1.99` (`rustup`, `rustc`, `cargo`, `rustfmt`, `clippy`)
- **Compilador/linker C** no Linux (`build-essential` via `apt` ou toolchain compatível em user-space como `zig cc`)
- **Laravel CLI** (`laravel` v0.5.1+ em `~/.laravel/bin`)
- **Node.js** `>= 22.18` / `>= 24.11` / `>= 26.0` (para build de assets Vite/Inertia)
- **Docker Desktop** com integração WSL ativada para a distro `Debian`
- **Terraform** `>= 1.17.0, < 2.0.0`

## Execução com Docker

1. Gere ou configure `laravel/.env` a partir de `laravel/.env.example` (não versionado) garantindo uma `APP_KEY` válida:

```bash
cd laravel
cp -n .env.example .env
laravel key:generate
cd ..
```

2. Suba a aplicação com Docker Compose:

```bash
docker compose up -d --build
```

3. Verifique status, logs, healthcheck e resposta HTTP:

```bash
docker compose ps
docker compose logs -f app
curl -fsS http://localhost:8000/up
curl -fsS http://localhost:8000/api/version
```

4. Consulte consumo de recursos ou encerre o ambiente:

```bash
docker stats --no-stream larust-piano-app
docker compose down
```

> **Nota (WSL sem integração nativa ativa no Docker Desktop):** enquanto a integração da distro `Debian` não estiver habilitada no Docker Desktop Settings, os mesmos comandos funcionam via `docker.exe compose ...`.

## Compilação, lint e testes

### Motor musical (`engine/`)

```bash
cd engine
cargo fmt --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --locked
```

### Plataforma web (`laravel/`)

```bash
cd laravel

# Formatação e lint Rust
cargo fmt --check
cargo clippy --all-targets -- -D warnings

# Compilação
cargo build

# Verificação e build do frontend
npm run types:check
npm run check
npm run build

# Execução local (sem banco externo; drivers em memória)
SESSION_DRIVER=memory CACHE_STORE=memory QUEUE_CONNECTION=sync \
  laravel serve --host 127.0.0.1 --port 8000
```

### Testes de integração do framework (`laravel/`)

O scaffold oficial do Laravel for Rust utiliza `.refresh_database()` em `laravel/src/testing.rs` (esperando uma URL PostgreSQL efêmera durante `cargo test`). Para executar os testes sem adicionar serviços permanentes ao `compose.yaml`:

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

## Validação Terraform (somente leitura / sem provisionamento)

```bash
cd infra/terraform
terraform fmt -check -recursive
terraform init -backend=false
terraform validate
```

> **Regra de projeto:** `terraform apply` nunca é executado automaticamente e nenhum provedor de nuvem ou backend remoto foi definido unilateralmente.

## Validação da documentação multilíngue

```bash
python3 scripts/check-docs-i18n.py
```

## Limitações e pendências atuais

- **Decisões arquiteturais pendentes:** itens `D3–D14` e a tecnologia gráfica de `D2` em [`planning/grill-002/09-maintainer-approval.md`](planning/grill-002/09-maintainer-approval.md) aguardam aprovação formal do Maintainer (síntese de áudio, backend MIDI físico, persistência, provedor de nuvem).
- **CI/CD e Releases GHCR:** workflows independentes em `.github/workflows/` (`app-ci.yml`, `containers.yml`, `infra-terraform.yml`, `release.yml`) e `.github/dependabot.yml`; ver [`.ai/adr/0002-devsecops-e-releases.md`](../../.ai/adr/0002-devsecops-e-releases.md). Tags `v*.*.*` são criadas exclusivamente pelo Maintainer.
- **Integração Docker Desktop ↔ WSL Debian:** habilitar a distro `Debian` nas configurações de WSL Integration do Docker Desktop para uso direto de `docker` sem `.exe`.
- **Toolchain C nativa no WSL Debian:** instalar `build-essential` (`gcc` + `libc6-dev`) quando conveniente, substituindo o wrapper user-space `zig cc`.

## Licença

**La Rust Piano** é software livre distribuído sob a licença **MIT** — consulte [`LICENSE`](../../LICENSE). As licenças originais das dependências e componentes upstream (como `laravel/LICENSE.md`) são preservadas integralmente.
