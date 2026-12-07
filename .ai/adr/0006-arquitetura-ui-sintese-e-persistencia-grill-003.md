# ADR 0006 — Arquitetura de UI, Síntese, Assets, Persistência e Timer (GRILL 003)

- **Status:** Aprovado (GRILL 003 — DEC-01 a DEC-04, DEC-09)
- **Data:** 2026-12-07
- **Decisor:** Maintainer

## Contexto

A GRILL 003 (4 rodadas × 4 subagentes com evidências estáticas REA/Ghidra sobre o Synthesia 10.9 e auditoria do workspace `engine/` + `laravel/`) identificou conflitos objetivos entre propostas preliminares da GRILL 002 e a governança aprovada posteriormente (`ADR 0003`, `ADR 0005`):

- `engine/Cargo.toml` impõe `license = "MIT"` e `unsafe_code = "forbid"`, e `engine/deny.toml` restringe licenças a permissivas (sem `LGPL-2.1`), conflitando com uma adoção direta de FluidSynth-DLL.
- Tratar `laravel/` (PostgreSQL) como única fonte autoritativa sem SQLite local impede uso 100 % offline do app desktop com biblioteca local e histórico.
- A escolha gráfica `D2-UI` precisa balancear baixa latência (60 fps) com acessibilidade, navegação por teclado e expansão i18n (`fr`/`pt-BR`/`en-US`).

## Decisão

1. **DEC-01 (`D2-UI` — Interface Desktop):** Aprovado `egui`/`eframe` (`wgpu`) atrás de `rp-render` 100 % orientado a dados, **condicionado a um spike técnico de 2 dias** validando: (a) AccessKit e navegação por teclado, (b) quebra/expansão de texto com margem de +35 % para i18n, e (c) renderização sustentada a 60 fps.
2. **DEC-02 (`D3` — Motor de Síntese):** Mantidos `unsafe_code = "forbid"` e a whitelist estrita do `deny.toml` no núcleo `engine/`. Auditar `rustysynth` (licença, MSRV e árvore transitiva) e executar benchmark de CPU/qualidade atrás de `trait SynthEngine` **antes** de avaliar qualquer exceção FFI/LGPL.
3. **DEC-03 (`D9` — Assets e Licenciamento):** Embutir 1 SoundFont (`.sf2`) com licença permissiva formalmente auditada + catálogo MIDI inicial estritamente em Domínio Público / CC0, validado por manifesto obrigatório e gate de CI.
4. **DEC-04 (`D12`/`XXX-3` — Persistência Local-First e Papel do `laravel/`):** Adotar arquitetura **local-first em SQLite 3 (WAL)** no desktop atrás de `trait SessionSink` (mantendo `rp-core` sem I/O). Na v1, `laravel/` atuará exclusivamente como distribuidor de catálogo DP/CC0 e receptor *append-only* unidirecional de métricas agregadas (`SessionFact`), **sem upload de arquivos `.mid` do usuário nem de caminhos locais**.
5. **DEC-09 (`D13` — Timer Windows):** Manter zero `unsafe` (`ADR 0005`) sem `timeBeginPeriod` até que medições empíricas bare metal com a AKAI MPK Mini Mk II provem necessidade real.

## Consequências

- `rp-core` e `rp-render` permanecem 100 % headless, determinísticos e protegidos contra troca futura de pintor gráfico.
- O app desktop funciona integralmente offline com biblioteca local e histórico, enquanto `laravel/` mantém papel claro e sem duplicação de regra de negócio na v1.
- A política MIT + `unsafe_code = "forbid"` permanece intacta até evidência empírica contrária.
- Requer auditoria pré-M2 de `rustysynth` e do SoundFont escolhido, bem como o spike de 2 dias de `egui` antes de consolidar M1.

## Fontes

- [Dossiê GRILL 003 (fr)](../../docs/fr/planning/grill-003/00-dossier.md)
- [Roadmap Revisado GRILL 003 (fr)](../../docs/fr/planning/grill-003/01-revised-roadmap.md)
- [ADR 0003](0003-motor-musical-m0-r01.md), [ADR 0005](0005-midi-fisico-e-calibracao-m0-r02.md)
