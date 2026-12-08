> **Idioma:** [Français](../../../fr/planning/grill-002/05-testing-strategy.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-002/05-testing-strategy.md) · [繁體中文](../../../zh-TW/planning/grill-002/05-testing-strategy.md)

# GRILL 002 — Estratégia de testes

Princípio (herdado da crítica GRILL 001): testabilidade nasce do desenho — Clock injetável, MIDI loopback, synth headless, cena como dados.

## Camadas
1. **Unidade (CI)**: `rp-core` — máquina de estado de notas/pedal (CC64 sustentado, notoff vs pedal), evaluator com casos MIDI fixos → fatos esperados (assert); trait `Clock` fake (tempo controlado); culling temporal da cena (dados puros).
2. **Integração (CI)**: MIDI loopback scriptado → pipeline evento→estado→evaluator sem áudio; synth headless/null (app roda sem áudio — conceito C13 do Synthesia); contrato HTTP com Laravel testado com JSON de exemplo versionado.
3. **Fumaça visual (CI opcional)**: rp-render produz cena → snapshot determinístico da DESCRIÇÃO da cena (não do pixels — egui não snapshotável; por isso a separação).
4. **Bancada física (só máquina do Maintainer)**: MPK real (midi-in→evento→som), A/B do timeBeginPeriod (D13), calibração de latência (M0), benchmark de render denso (M3).

## Regras
- Nenhum teste de CI depende de dispositivo físico, áudio real ou rede externa.
- Casos MIDI de referência versionados no repo (fixtures, não gravados do Synthesia).
- O evaluator é a âncora do motor de aprendizado: seus casos definem os critérios de avaliação propostos (acerto de nota, timing, sustain) — revisão do Maintainer antes de M4.
