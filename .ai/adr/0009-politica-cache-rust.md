# ADR 0009 — Política de Gerenciamento de Artefatos e Caches Rust

- **Status:** Aprovado
- **Data:** 2026-12-08
- **Decisor:** Maintainer

## Contexto

O monorepo **La Rust Piano** mantém dois projetos Rust independentes (`engine/` com 414 pacotes e `laravel/` com 448 pacotes no `Cargo.lock`) desenvolvidos em paralelo por múltiplos executores em máquinas heterogêneas — incluindo o servidor Debian 13 **Berrio** (4 núcleos, 7,8 GiB RAM, ~16 GB livres em `ext4`, sem suporte a CoW reflinks, com worktrees simultâneos) e ambientes desktop (Windows/WSL/macOS), sem presumir que todos os worktrees residam na mesma máquina.

A auditoria local comprovou dois riscos estruturais:

1. Sem visibilidade contínua, diretórios `target/` e `build-dir` acumulam gigabytes silenciosamente por worktree.
2. `laravel/.cargo/config.toml` direcionava `build.build-dir` para um caminho estático compartilhado (`{cargo-cache-home}/build/laravel-rust`) sem isolamento por worktree, expondo executores concorrentes na mesma máquina a bloqueio serial (`.cargo-lock` grosso no Cargo `stable`), invalidação mútua de cache incremental, risco de artefatos cruzados entre branches e `cargo clean` destrutivo cruzado.

## Decisão

1. **Alerta informativo e não bloqueante no `pre-push` (Lefthook):**
   - Todo `git push` executa, em paralelo aos demais jobs do [lefthook.yml](../../lefthook.yml), o verificador multiplataforma em Python 3 stdlib [check-rust-cache.py](../../scripts/check-rust-cache.py) (zero dependências externas), compatível com Windows, Linux e macOS.
   - O gatilho de alerta é fixado em **`600 MB` decimais SI (`600.000.000` bytes)** sobre os artefatos de compilação do **worktree atual** (`target_directory` e `build_directory` efetivos de `engine/` e `laravel/`).
   - O hook é estritamente informativo e retorna sempre código de saída **`0`**, inclusive quando o alerta dispara, quando a medição é parcial ou quando o próprio verificador ou o interpretador falha/está indisponível.
2. **Resolução efetiva sem parser incompleto:**
   - Para o worktree atual, o verificador consulta o próprio Cargo via `cargo metadata --no-deps --offline --format-version 1` em cada workspace (`cwd=engine`, `cwd=laravel`), respeitando integralmente a hierarquia de `.cargo/config.toml`, diretivas `include` (`config.local.toml`), variáveis de ambiente (`CARGO_TARGET_DIR`, `CARGO_BUILD_BUILD_DIR`, `CARGO_HOME`) e templates internos do Cargo.
   - Se `cargo metadata` falhar, expirar ou não estiver disponível, aplica-se fallback explícito para `<workspace>/target` com o estado rotulado como **`PARCIAL`**.
3. **Visão acumulada por máquina com fronteira estrita de isolamento:**
   - Além do total do worktree atual, o relatório exibe a visão acumulada dos artefatos dos worktrees locais deste projeto descobertos via `git worktree list --porcelain` (restrito à máquina atual).
   - Para worktrees irmãos, o verificador inspeciona **exclusivamente** os diretórios de artefatos `<worktree>/engine/target` e `<worktree>/laravel/target`, sem jamais acessar código-fonte, `.env`, `.git`, `.cargo/config.local.toml` ou credenciais alheias.
   - O volume global de `CARGO_HOME/{registry,git}` e o espaço livre do disco são apresentados separadamente como contexto da máquina (sem distorcer o limiar de `600 MB` por worktree).
4. **Integridade da medição e transparência de estados:**
   - A contagem usa `st_size` portátil, `follow_symlinks=False` e detecção explícita de symlinks POSIX e junctions/reparse points NTFS (Windows), jamais seguindo links para fora do escopo autorizado.
   - Raízes sobrepostas são deduplicadas por caminho canônico (`os.path.realpath`) e hardlinks por `(st_dev, st_ino)` quando `st_nlink > 1` e `st_ino != 0`.
   - Toda saída classifica explicitamente o estado da medição: **`COMPLETA`**, **`PARCIAL`** (prefixo `>=` e causa explícita: fallback, orçamento de tempo, erro transitório de E/S, link não seguido ou worktree irmão indisponível/externo) ou **`INDISPONÍVEL`**.
5. **Proibição de limpeza automática vs. GC nativo do Cargo:**
   - **Proibição do projeto:** nenhum hook, script do repositório ou agente de IA executa limpeza automática ou destrutiva de caches ou artefatos.
   - **Manutenção manual segura (preservando incremental útil):** quando alertado, recomenda-se a escada manual: inspeção (`cargo clean --dry-run`), remoção de perfis pesados preservando dev/incremental (`cargo clean --release`, `cargo clean --doc`), limpeza apenas dos crates do projeto preservando dependências compiladas (`cargo clean --workspace` / `cargo clean -p <crate>`) ou `cargo clean` manual completo quando necessário.
   - **GC nativo do Cargo `>= 1.88`:** o próprio binário `cargo` realiza garbage collection automático exclusivamente sobre entradas obsoletas do cache global `$CARGO_HOME/{registry,git}` (3 meses rede / 1 mês local; inativo em `--offline`/`--frozen`), configurável individualmente pelo usuário via `cache.auto-clean-frequency` (inclusive `"never"`). O projeto não aciona, não força nem substitui esse comportamento por limpeza automática própria.
6. **Isolamento de `build-dir` por worktree (coordenado):**
   - `CARGO_HOME/{registry,git}` permanece compartilhado por máquina (padrão seguro do Cargo).
   - `target-dir` e `build-dir` ficam isolados por worktree em `{workspace-root}/target` em `engine/` e `laravel/` (evitando contenção de `.cargo-lock`, artefatos cruzados e caches órfãos após remoção de worktrees), mantendo `laravel/.cargo/config.local.toml` como opt-in local. A alteração efetiva de `laravel/.cargo/config.toml` depende de coordenação prévia com Laurent.
   - Ferramentas externas de cache (`sccache`, `kache`, `cargo-sweep`, `cargo-cache`, `cargo-gc`, `cargo-steward`) permanecem fora da instalação base obrigatória.
7. **Artefatos jamais versionados e separação Local vs. CI:**
   - `target/` é ignorado no [.gitignore](../../.gitignore) raiz (defesa em profundidade além de `engine/.gitignore` e `laravel/.gitignore`) e em `laravel/.dockerignore`.
   - Caches do CI ([app-ci.yml](../../.github/workflows/app-ci.yml) com `Swatinem/rust-cache`, `CARGO_INCREMENTAL=0`, `CARGO_BUILD_BUILD_DIR='{workspace-root}/target'`) e do Docker ([laravel/Dockerfile](../../laravel/Dockerfile) + Buildx `type=gha` em [containers.yml](../../.github/workflows/containers.yml)) permanecem desacoplados do ambiente local e do hook Lefthook.
8. **Escopo reservado (fora desta entrega):**
   - A otimização de `[profile.dev]` em `engine/Cargo.toml` fica reservada para coordenação futura com o OpenCode (em andamento no M2/R05).

## Consequências

- Visibilidade proativa de consumo por worktree e acumulado na máquina sem bloquear pushes nem degradar o fluxo incremental local.
- Zero dependências externas adicionais; transparência explícita quando medições forem parciais ou indisponíveis.
- Cada worktree ativo mantém seu próprio `target/` (custo de disco mitigado pelo alerta de `600 MB` e limpeza manual seletiva).
- A visão acumulada cobre worktrees locais vinculados via `git worktree list` e os diretórios padrão `<wt>/{engine,laravel}/target` dos worktrees irmãos (sem detectar clones independentes nem `CARGO_TARGET_DIR` customizados em worktrees alheios).

## Fontes

- [lefthook.yml](../../lefthook.yml), [check-rust-cache.py](../../scripts/check-rust-cache.py), [test_check_rust_cache.py](../../scripts/test_check_rust_cache.py)
- [ADR 0004 — Proteção Local de Desenvolvimento](0004-git-hooks-locais.md), [Regras de Governança](../regras.md)
- [Guia Git Hooks (fr)](../../docs/fr/guides/git-hooks.md), [Guia Git Hooks (pt-BR)](../../docs/pt-BR/guides/git-hooks.md), [Guia Git Hooks (en-US)](../../docs/en-US/guides/git-hooks.md)
- [app-ci.yml](../../.github/workflows/app-ci.yml), [containers.yml](../../.github/workflows/containers.yml), [laravel/Dockerfile](../../laravel/Dockerfile)
