> **Idioma:** [Français](../../../fr/planning/grill-002/08-development-roadmap.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-002/08-development-roadmap.md) · [繁體中文](../../../zh-TW/planning/grill-002/08-development-roadmap.md)

# GRILL 002 — Roadmap incremental v1

Cada milestone termina funcional e testável. Nada de implementação antes da aprovação do Maintainer (09).

## M0 — Bancada e fundação
- Trait `Clock` (QPC monotônico) + teste com clock fake no CI.
- MIDI-in da MPK real (midir/WinMM) → log de eventos na tela do console.
- **Calibração de latência da MPK + A/B timeBeginPeriod (D13)** — primeira bancada física.
- Critério de saída: eventos da MPK aparecem com timestamp QPC; hipóteses D10 recalibradas com número MEDIDO.

## M1 — Teclado na tela
- Janela egui; teclado desenhado; teclas acendem com NoteOn/Off da MPK (sem áudio).
- Cena como dados (rp-render) já separada da pintura.
- Critério: tocar na MPK acende a tecla certa em <1 frame.

## M2 — Som (motor de síntese)
- `trait SynthEngine` + FluidSynth-DLL (link dinâmico) + SF2 embutido (licença verificada — R3) + headless/null.
- Tocar nota na MPK soa no buffer do cpal; fail-fast com mensagem se a DLL/SF2 não carregar (conceito C13).
- Critério: e2e p99 medido (não aspirado) e registrado em docs/planning/benchmarks/.
- *Experimento opcional*: oxisynth atrás da trait — SOMENTE após verificação T5.

## M3 — Notas caindo
- Sequencer simples (arquivo MIDI → eventos agendados pelo Clock) + cena FallingNotes (culling temporal) + relógio musical; render denso medido.
- **Critério de eliminação do render (escrito antes do M3)**: se o pintor escolhido não sustentar 60 fps com a carga alvo, trocar APENAS a camada de pintura (rp-render continua dado).
- Critério de saída: música tocando com notas caindo sincronizadas ao áudio (correção, não comando — T2).

## M4 — Modo melodia + evaluator
- Clock pausável (espera-a-nota); evaluator (esperado×realizado, com estado de pedal) → fatos (ritmo, melodia, total).
- Benchmarks "pianista mais rápido" e "orquestra virtual" (bancada A).
- Critério: sessão de prática gera fatos corretos com casos de fixture.

## M5 — Plataforma Laravel
- Catálogo + perfis; POST de fatos (idempotente); telas web de progresso; fila offline append-only.
- Deploy por Terraform (pipeline infra independente).
- Critério: praticar offline → fatos sincronizam; progresso visível na web.

## Fase 2 (explicitamente fora da v1)
Partitura/MusicXML, teclado iluminado físico, soundfonts do usuário com UI, WinRT/WinMIDI2 backend, rede/store do app, estatísticas finas (C16 completo), mobile (após verificação midir-Android).
