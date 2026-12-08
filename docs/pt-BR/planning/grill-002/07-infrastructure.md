> **Idioma:** [Français](../../../fr/planning/grill-002/07-infrastructure.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-002/07-infrastructure.md) · [繁體中文](../../../zh-TW/planning/grill-002/07-infrastructure.md)

# GRILL 002 — Infraestrutura e CI/CD (Terraform, pipelines independentes)

Premissas: portfólio público; simplicidade; pipelines independentes para aplicação e infraestrutura; Terraform separado.

## Repositórios/pipelines
1. **Repositório do app (la Rust Piano)** — pipeline "app": lint/clippy/fmt → testes unit+integração (CI headless: clock fake, loopback, synth null) → build Windows (fixar versões: midir 0.11.2, cpal 0.18.2, egui 0.38, FluidSynth 2.4.8) → artefato (binário + FluidSynth.dll + SF2 embutido) → tag de release manual.
2. **Repositório da plataforma Laravel** — pipeline "web": composer test/pest → build imagem Docker → deploy.
3. **Repositório de infraestrutura (Terraform)** — pipeline "infra": fmt/validate/plan → apply manual (nunca automático); state remoto; NENHUMA mudança de infra via pipeline do app.
- Regra de independência: o pipeline do app NUNCA provisões infra; o de infra NUNCA publica artefato do app.

## Ambiente (mínimo para portfólio)
- Windows dev machine (Maintainer) = bancada física (M0–M4 benchmarks).
- Hospedagem da plataforma Laravel: 1 host/instância simples (Docker Compose) provisionada por Terraform — banco SQL gerenciado ou no host; backups.
- CI: runner padrão (GitHub Actions/Azure — escolha XXX do Maintainer); sem runners self-hosted na v1.
- Docker 4/6 GB: usado como limitador do benchmark de carga (bancada B), não como ambiente do app desktop (o app desktop roda em Windows real — áudio/MIDI não em contêiner).

## Segurança de infra
- Segredos em secret store do CI, nunca no repo; Terraform state com acesso restrito; HTTPS no único endpoint público (plataforma web); sem credenciais embutidas no app (acesso ao Laravel é público de leitura + POST idempotente — autenticação de perfil: XXX se o Maintainer quiser contas).

## O que NÃO fazer na v1
- CDN, autoscaling, múltiplos ambientes (staging), observabilidade paga — portfólio não precisa; telemetria do app: não.
