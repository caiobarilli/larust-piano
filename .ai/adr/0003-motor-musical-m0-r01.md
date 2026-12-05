# ADR 0003 — Fronteira do Motor Musical Nativo em Rust e Escopo M0/R01

- **Status:** Aprovado (PLAN 002 Opção A / EXEC 009)
- **Data:** 2026-12-05
- **Decisor:** Maintainer

## Contexto

Com a fundação web (`laravel/`, `ADR 0001`) e pipelines DevSecOps (`ADR 0002`) estáveis na `main`, o projeto precisa iniciar o motor musical de forma incremental, determinística e testável sem acoplar prematuramente UI gráfica, driver físico MIDI ou motor de síntese.

## Decisão

1. **D1 (Licenciamento e BASS):** projeto open source sob a licença **MIT** (`LICENSE` na raiz; `license = "MIT"` em `engine/Cargo.toml` herdada pelos crates internos); BASS descartado (sem uso de binário proprietário fechado). As licenças originais das dependências e componentes upstream permanecem preservadas.
2. **Identidade oficial:** **La Rust Piano** — assistente musical open source para aprender piano, combinando engenharia de software, performance, educação musical e um toque francês de arte.
3. **D2 (Fronteira arquitetural — parcial):** motor musical nativo em Rust isolado no workspace `engine/`, integrado à plataforma web central em **Laravel for Rust** (`laravel/`). **A tecnologia gráfica/UI permanece em aberto** até aprovação específica nas rodadas de M1.
4. **Escopo M0/R01:** abertura do teto de escopo exclusivamente para `engine/` com:
   - `rp-core`: contrato `MidiEvent`/`MidiMessage`, estado determinístico de notas, acordes e pedais (CC64/66/67), `trait Clock`, `MonotonicClock` e `FakeClock`.
   - `rp-midi`: `trait MidiBackend` e backend `LoopbackBackend` determinístico para testes headless.
5. **Decisões ainda pendentes:** `D3–D14` e a tecnologia gráfica de `D2` permanecem sem aprovação (não assumidas unilateralmente).

## Consequências

- `engine/` compila e roda testes 100% headless no CI Linux (`App CI Gate`) sem dependências externas ou hardware físico.
- Contratos `Clock`, `MidiEvent` e `MidiBackend` destravam R02 (MIDI físico/calibração) e demais marcos sem retrabalho estrutural.
- `laravel/`, Docker e `infra/terraform/` permanecem preservados e independentes.

## Fontes

- `LICENSE`, `README.md`
- `docs/fr/planning/grill-002/09-maintainer-approval.md`
- `engine/Cargo.toml`, `engine/crates/rp-core/`, `engine/crates/rp-midi/`
- `.github/workflows/app-ci.yml`, `.ai/teto.md`
