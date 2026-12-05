# Pitfalls (Armadilhas Provadas)

Teto: 80 linhas

Registre somente armadilhas comprovadas em execução real, com causa e mitigação.

1. **Testes originais do Laravel Rust exigem banco em `testing.rs`**
   - Causa: `laravel/src/testing.rs` chama `.refresh_database()` no boot dos testes (`tests/api.rs`, `tests/welcome.rs`), enquanto o servidor (`laravel serve`) não conecta ao banco quando `SESSION_DRIVER=memory`, `CACHE_STORE=memory` e `QUEUE_CONNECTION=sync`.
   - Mitigação: em `cargo test` local ou no CI, usar serviço/container efêmero `postgres:18-alpine` descartado após o teste — sem adicionar Postgres ao `compose.yaml`.

2. **`docker.exe` no WSL trava se stdin ficar aberto em pipelines/subshells**
   - Causa: sem integração nativa `/var/run/docker.sock` na distro Debian, chamadas a `docker.exe` via interop Windows podem aguardar stdin.
   - Mitigação: redirecionar `</dev/null` em chamadas não-interativas a `docker.exe` até ativar WSL Integration no Docker Desktop.

3. **Zig `cc` wrapper e target triple `x86_64-unknown-linux-gnu`**
   - Causa: o crate `ring` passa `--target=x86_64-unknown-linux-gnu` ao compilador C; `zig cc` espera `-target x86_64-linux-gnu`.
   - Mitigação: wrapper `~/.local/bin/cc` traduz o triple ou instalar `build-essential` nativo no Debian.

4. **Filtros `paths:` no trigger `pull_request` travam required checks**
   - Causa: se um workflow com `paths:` não dispara no PR, checks obrigatórios na proteção da `main` ficam eternamente `Expected / Pending`.
   - Mitigação: disparar em todo `pull_request`, detectar arquivos alterados num job `changes` leve e finalizar com um job agregador `Gate` (`if: always()`).

5. **Dependência decorativa `vgpu` no starter kit Laravel Rust**
   - Causa: `vgpu@^0.6.0` trazia `@modelcontextprotocol/server` vulnerável (2 HIGH) apenas para animação WebGPU do Welcome.
   - Mitigação: removida na EXEC 008 Fase 1 (`npm audit` = 0 vulnerabilidades).

6. **`cargo-deny` em virtual workspace interno (`engine/`) com `wildcards = "deny"`**
   - Causa: membros internos sem `license` SPDX disparam `error[unlicensed]`; dependências internas `path = "..."` sem `version` explícita disparam `error[wildcard]`.
   - Mitigação: declarar `license = "MIT"` em `engine/Cargo.toml` (`[workspace.package]`) com `license.workspace = true` nos crates internos (mantendo `cargo-deny` rigoroso sem `[licenses.private] ignore = true`) e `version` explícita nas dependências internas por path.
