# La Rust Piano

**La Rust Piano** é um assistente musical open source para aprender piano, combinando engenharia de software, performance, educação musical e um toque francês de arte. Construído como implementação própria e independente inspirada tecnicamente no Synthesia, combina **Laravel for Rust** para a plataforma web/API, um motor musical nativo em **Rust** (`engine/`), **Docker** para empacotamento reproduzível e **Terraform** para Infraestrutura como Código desacoplada.

> **Nota sobre decisões arquiteturais:** os documentos em [`docs/research/synthesia/`](docs/research/synthesia/) e [`docs/planning/`](docs/planning/) consolidam pesquisas técnicas (RECONs) e propostas de arquitetura (Grill Sessions 001 e 002) que **ainda aguardam aprovação formal do Maintainer**. Nenhum banco de dados, cache, fila ou provedor de nuvem foi adotado como decisão arquitetural definitiva nesta etapa.

## Objetivos técnicos

- Estabelecer uma fundação limpa, reproduzível e auditável em **WSL Debian**.
- Executar a plataforma web/API com **Laravel for Rust** (sem PHP no runtime da aplicação).
- Isolar empacotamento e execução local via **Docker** multi-stage com container não-root e superfície mínima.
- Manter a **Infraestrutura como Código (Terraform)** logicamente separada em `infra/terraform/`, pronta para pipelines independentes.
- Preservar integralmente a base de pesquisa (`docs/research/synthesia/`) e planejamento (`docs/planning/`), mantendo `_ref/` fora do controle de versão.

## Stack instalada nesta fundação

| Componente | Versão validada | Origem |
| --- | --- | --- |
| Sistema (WSL2) | Debian GNU/Linux 13 (trixie) | Ambiente local |
| Rust / Cargo | `rustc 1.100.1` / `cargo 1.100.1` (`rustup 1.29.3`) | Oficial (`rustup.rs`) |
| Laravel CLI | `0.5.1` | Oficial (`laravel/cli-releases`) |
| Laravel for Rust | `laravel-rust 0.2.0` (Rust edition `2024`, MSRV `1.99`) | Oficial (`crates.io` via `laravel new --rust`) |
| Frontend do scaffold | Inertia v3 + React 19 + TypeScript 5.9 + Tailwind CSS 4 + Vite Plus 1.8 (`Node.js 26.13.1`) | Scaffold oficial Laravel Rust |
| Docker / Compose | Docker `29.10.1` / Docker Compose `v5.8.1` | Docker Desktop (host Windows) |
| Terraform | `1.17.3` (`linux_amd64`) | Oficial (`releases.hashicorp.com`) |

## Estrutura do repositório

```text
larust-piano/
├── compose.yaml                # Orquestração local (serviço único, sem DB/cache/filas)
├── docs/
│   ├── planning/
│   │   ├── grill-001/          # Propostas iniciais (não aprovadas)
│   │   └── grill-002/          # Consolidação técnica e roadmap proposto (não aprovado)
│   └── research/
│       └── synthesia/          # Dossiê técnico estático (RECONs 001–009)
├── infra/
│   └── terraform/              # IaC desacoplada (bootstrap validado, sem provedor definido)
├── laravel/
│   ├── Dockerfile              # Multi-stage build (Node + Rust release + Debian slim não-root)
│   ├── .dockerignore
│   ├── Cargo.toml
│   ├── Cargo.lock
│   ├── src/                    # Aplicação Laravel for Rust (rotas, handlers, config, models)
│   ├── resources/              # Views MiniJinja e frontend Inertia/React/TypeScript
│   ├── database/               # Migrations e seeders do scaffold oficial
│   └── tests/                  # Testes de integração originais do framework
├── .gitignore                  # Mantém _ref/, segredos e artefatos locais fora do Git
└── README.md
```

## Requisitos de desenvolvimento (WSL Debian)

- **Rust** `>= 1.99` (`rustup`, `rustc`, `cargo`, `rustfmt`, `clippy`)
- **Compilador/linker C** no Linux (`build-essential` via `apt` ou toolchain compatível em user-space como `zig cc`)
- **Laravel CLI** (`laravel` v0.5.1+ em `~/.laravel/bin`)
- **Node.js** `>= 22.18` / `>= 24.11` / `>= 26.0` (para build de assets Vite/Inertia)
- **Docker Desktop** com integração WSL ativada para a distro `Debian` (Settings → Resources → WSL Integration)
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

## Compilação, lint e testes (Laravel Rust)

Todos os comandos abaixo são executados em `laravel/`:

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

### Testes originais do framework

O scaffold oficial do Laravel for Rust utiliza `.refresh_database()` em `laravel/src/testing.rs` (esperando uma URL PostgreSQL efêmera durante `cargo test`). Para executar os testes originais sem adicionar serviços permanentes ao `compose.yaml`:

```bash
# Exemplo com instância efêmera descartada após o teste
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

> **Regra de projeto:** `terraform apply` não é executado nesta etapa e nenhum provedor de nuvem ou backend remoto foi definido unilateralmente.

## Limitações e pendências atuais

- **Decisões arquiteturais pendentes:** itens `D1–D14` em [`docs/planning/grill-002/09-maintainer-approval.md`](docs/planning/grill-002/09-maintainer-approval.md) aguardam aprovação do Maintainer (UI, motor de síntese, backend MIDI, persistência, provedor de nuvem).
- **Funcionalidades musicais:** ainda não implementadas (fora de escopo da fundação).
- **Dependência transitiva `vgpu`:** removida na EXEC 008 Fase 1 (`npm audit` = 0 vulnerabilidades).
- **CI/CD e Releases GHCR:** workflows configurados em `.github/workflows/` (`app-ci.yml`, `containers.yml`, `infra-terraform.yml`, `release.yml`) e `.github/dependabot.yml`; ver [`.ai/adr/0002-devsecops-e-releases.md`](.ai/adr/0002-devsecops-e-releases.md). Tags `v*.*.*` são criadas exclusivamente pelo Maintainer.
- **Integração Docker Desktop ↔ WSL Debian:** habilitar a distro `Debian` nas configurações de WSL Integration do Docker Desktop para uso direto de `docker` sem `.exe`.
- **Toolchain C nativa no WSL Debian:** instalar `build-essential` (`gcc` + `libc6-dev`) quando conveniente, substituindo o wrapper user-space `zig cc`.

## Licença

**La Rust Piano** é software livre distribuído sob a licença **MIT** — consulte [`LICENSE`](LICENSE). As licenças originais das dependências e componentes upstream (como `laravel/LICENSE.md`) são preservadas integralmente.
