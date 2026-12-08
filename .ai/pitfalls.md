# Pitfalls (Armadilhas Provadas)

Teto: 80 linhas

Registre somente armadilhas comprovadas em execução real, com causa e mitigação.

1. **Testes originais do Laravel Rust exigem banco em `testing.rs`**
   - Causa: `laravel/src/testing.rs` chama `.refresh_database()` no boot dos testes (`tests/api.rs`, `tests/welcome.rs`), enquanto o servidor (`laravel serve`) não conecta ao banco quando `SESSION_DRIVER=memory`, `CACHE_STORE=memory` e `QUEUE_CONNECTION=sync`.
   - Mitigação: em `cargo test` local ou no CI, usar serviço/container efêmero `postgres:18-alpine` descartado após o teste — sem adicionar Postgres ao `compose.yaml`.

2. **`docker.exe` no WSL trava se stdin ficar aberto em pipelines/subshells**   - Causa: sem integração nativa `/var/run/docker.sock` na distro Debian, chamadas a `docker.exe` via interop Windows podem aguardar stdin.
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

7. **`rustsec/audit-check` falha em push para `main` quando há warnings (unmaintained)**
   - Causa: com o gráfico do `eframe` (M1), `cargo audit` passou a reportar 4 avisos
     `unmaintained` (ttf-parser RUSTSEC-2026-0192; zbus_names/zvariant/zvariant_derive
     RUSTSEC-2026-0370..0372, via `accesskit_unix`). Com findings, o action cria um
     check run via Checks API; o token de `push` nesta org não tem `checks: write`
     (`Resource not accessible by integration`) — em PRs o evento não exige isso.
   - Mitigação: `permissions: {contents: read, checks: write}` apenas no job
     `engine-security` (`app-ci.yml`). Avisos permanecem visíveis como anotações;
     substituição do `ttf-parser` (→ `skrifa`) é pendência documentada na fila.

8. **Job `Engine Physical MIDI (macos-latest)` cancelado com 0 steps (~15 min)**
   - Causa: runner macOS travado na fase de provisionamento (2 ocorrências seguidas em
     push para main, 07/12/2026, runs 47859666742 e 47886354450); nenhum step executa.
     Flake de infraestrutura upstream, não relacionado ao código.
   - Mitigação: "Re-run failed jobs" no run (ação do Maintainer); monitorar recorrência.
     Alternativa de política (macOS não-bloqueante) exige decisão do Maintainer.

9. **`eframe` com `default-features = false` compila sem backends gráficos**
   - Causa: o feature `wgpu` do eframe ativa `egui-wgpu` sem `egui-wgpu/default`
     (`wgpu/default`), então nenhum backend (dx12/metal/vulkan/gl) é compilado — a
     janela compila e entra em pânico só no runtime (`Instance::new`).
   - Mitigação: dependência direta `egui-wgpu` (default-features=false) + feature
     própria encaminhando `egui-wgpu/default` nos features default do crate; smoke
     `--check-gpu` (Instance + enumerate_adapters) nos 3 SOs do CI (app-ci.yml).

10. **`vp check` (`laravel/`) formata todos os `.json` sob `laravel/`, mas `changes` ignorava `database/**/*.json`**
    - Causa: `laravel/vite.config.ts` impõe `tabWidth: 4` em todos os `.json` não ignorados; `laravel/database/catalog/manifest.json` (PR #27, 2 espaços) pulou o job `frontend` em PRs e falhou apenas no `push` da `main` (runs `47991231807`, `47994502104`, `47996552067`).
    - Mitigação: incluir `laravel/.*\.json$` no filtro `frontend` do `app-ci.yml` e `laravel/database/**.json`/`laravel/*.json` no `lefthook.yml`.

11. **Timeout TCP transitório (`os error 110`) em `dtolnay/rust-toolchain` no `push` da `main`**
    - Causa: erro transitório de rede ao baixar `static.rust-lang.org/dist/channel-rust-stable.toml` (run `47996552067`, job `Engine Quality, Build & Tests`); o retry interno do action só repete em falha de checksum, não em timeout TCP.
    - Mitigação: confirmar ausência de regressão no código e reexecutar o job/pipeline.
