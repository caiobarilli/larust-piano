# ADR 0007 — Escopo Musical, Pedagógico, Multiplataforma e Identidade Visual v1 (GRILL 003)

- **Status:** Aprovado (GRILL 003 — DEC-05 a DEC-08, DEC-10, DEC-11)
- **Data:** 2026-12-07
- **Decisor:** Maintainer

## Contexto

A inspeção das 10 capturas funcionais e o confronto com o roadmap M0–M5 (`grill-002/08-development-roadmap.md`) mostraram lacunas funcionais (Free Play, teclado virtual, divisão de mãos, biblioteca local, acessibilidade) ao lado de risco de inchaço silencioso de escopo na v1. Foi necessário definir cortes objetivos entre Essencial v1 (M0–M5) e Fase 2 (M6+).

## Decisão

1. **DEC-05 (`D7` — Etiquetas):** M1 entregará apenas `None` e `English` (`C/C#/D`); modos de solfejo (fixo/móvel), graus da escala e oitavas ficam para pós-M4 (com ganchos limpos em `rp-core::theory`).
2. **DEC-06 (Teoria Musical):** `ChordDetector` (entregue em M5) operará com **slash-bass (`C/E`) ON por padrão** (toggleável) sobre notas ativas + sustain (`CC64`), e `MinorSolfegeMode::LaBased` como padrão do enum de solfejo móvel.
3. **DEC-07 (Escopo MIDI e Metrônomo v1):** v1 inclui entrada MIDI + sintetizador interno + metrônomo de clique simples (tempo forte/fraco orientado a `TimeSignature`). MIDI-out externo, Key Lights (`D8`), `SysEx`, `BankSelect`, gravador multipista `.mid` e padrões de bateria ficam para a Fase 2.
4. **DEC-08 (`D11` — Modos de Prática e Avaliação v1):** v1 inclui `Watch & Listen`, `MelodyPractice` (**`CC64` estrito na avaliação lógica** — exige tecla fisicamente pressionada — e **livre na síntese sonora**) e `RhythmPractice` alimentando `SessionFact` imutável. `Recital`, `MusicXML`/`.kar` e gráficos avançados ficam para a Fase 2.
5. **DEC-10 (`D6`/`XXX-4` — Plataformas e Perfis):** CI contínuo nos 3 SOs (`ADR 0005`), release/QA em tempo real inicial focado em **Windows** na v1, e **perfis locais anônimos** (autenticação remota opcional apenas em M5).
6. **DEC-11 (Identidade Visual):** Mantida **estritamente em aberto** e desacoplada da lógica via tokens semânticos `VisualRole` em `rp-render` até rodada dedicada de Design. Nenhuma estética proprietária do Synthesia será copiada.

## Consequências

- M1–M4 permanecem enxutos e testáveis como fatias verticais entregáveis, sem sacrificar a extensibilidade do núcleo (`rp-core::theory`, `Evaluator`, `SessionFact`, `VisualRole`).
- Teclado virtual por scancode físico entra na v1 para viabilizar testes e uso sem controladora MIDI física.
- Identidade de música utiliza chave dupla (`file_sha256` + `chart_fingerprint`) para preservar histórico mesmo quando metadados de texto do arquivo `.mid` mudam.
- Regras de segurança obrigatórias no núcleo: parser MIDI defensivo (limites rígidos, zero `unwrap()`, fuzzing), teto de retângulos em `SceneFrame` contra "Black MIDI" e proteção contra symlink loops no scanner.

## Fontes

- [Dossiê GRILL 003 (fr)](../../docs/fr/planning/grill-003/00-dossier.md)
- [Roadmap Revisado GRILL 003 (fr)](../../docs/fr/planning/grill-003/01-revised-roadmap.md)
- [ADR 0006](0006-arquitetura-ui-sintese-e-persistencia-grill-003.md)
