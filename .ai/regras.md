# Regras

Teto: 80 linhas

## Papéis

- **Maintainer (humano):** decide escopo, arquitetura (ex.: D1–D14), aprova PRs, faz merge na `main` e cria tags/releases.
- **Session Assistant / Orquestrador:** planeja, fatia entregas, escreve especificações e revisa relatórios. Não executa nem faz merge.
- **Executores (AGY / OpenCode):** implementam em branch exclusiva, validam localmente e reportam com evidências. Não fazem merge, push direto na `main` nem `force-push`.

## Fluxo

- Trabalhar sempre em branch exclusiva criada a partir da `main` atualizada.
- Commits organizados por fase, somente com validações locais verdes (sem `--no-verify`; ver `ADR 0004`).
- Sem rodapé de coautoria de IA nos commits.
- Dúvida sobre decisão arquitetural não aprovada: registrar como pendência e não inventar decisão.
- Não parar nem remover containers que não pertençam ao projeto (`larust-piano-*`).
- Preservar `docs/{fr,pt-BR,en-US}/research/synthesia/`, `docs/{fr,pt-BR,en-US}/planning/grill-001|002/` e `laravel/.agents/skills/`.

## Ambiente

- Desenvolvimento e validação em WSL Debian 13 (trixie).
- Laravel for Rust vive em `laravel/` (sem PHP no runtime da aplicação).
- Infraestrutura Terraform vive isolada em `infra/terraform/` (pipeline independente; `terraform apply` nunca automático).
- Docker Desktop no host Windows provê o daemon; não instalar segundo Docker Engine no WSL.

## Qualidade e Segurança

- Verdade FIRST: nunca declarar etapa ou workflow verde sem execução efetiva observada.
- Nenhuma vulnerabilidade HIGH/CRITICAL conhecida mascarada para forçar CI verde.
- Segredos, chaves, `.env`, `_ref/`, `target/`, `node_modules/`, `.terraform/` e `*.tfstate*` ficam fora do Git.
- Não acessar arquivos de credenciais existentes do host.
- Afirmação sobre ferramenta externa exige fonte oficial ou verificação direta no código.

## Governança `.ai/`

- Cada arquivo principal em `.ai/` declara um teto de linhas verificado no CI.
- Para caber no teto, condensa-se a forma, nunca os fatos.
- Skills próprias do projeto vivem em `.ai/skills/` e são expostas sem duplicação em `.agents/skills/` via symlink para descoberta nativa por AGY e OpenCode.
- Não duplicar instruções de `laravel/AGENTS.md` nem das 8 skills oficiais em `laravel/.agents/skills/`.
- Documentação pública em `docs/` preserva paridade em `fr` (canônico), `pt-BR`, `en-US` e `zh-TW`: agentes consultam um único idioma por tarefa; durante o desenvolvimento, novos ADRs operacionais ficam em `fr` em `.ai/adr/` (com `README.md` e `.ai/fila.md` atualizados) e a consolidação pública multilíngue é diferida para a etapa final (`ADR 0013`), sem desativar `check-docs-i18n.py`.
