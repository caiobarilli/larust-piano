> **Idioma:** [Français](../../../fr/planning/grill-002/06-benchmark-strategy.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-002/06-benchmark-strategy.md) · [繁體中文](../../../zh-TW/planning/grill-002/06-benchmark-strategy.md)

# GRILL 002 — Estratégia de benchmarks (D5, D10, D13)

Status: plano; nenhum número medido. Todos os valores de D10 são HIPÓTESES DE BANCADA (M0).

## Bancada A — bare metal Windows (latência e2e)
- Pré-requisito: **calibrar a latência própria da MPK** (evento no dispositivo → timestamp no app) e subtraí-la do e2e antes de avaliar o app.
- Cenário 1 (M0): par de medições com `timeBeginPeriod` ON/OFF (60 s pareado, mesma carga): jitter de wakeup, jitter do callback MIDI, e2e p99. Descartar o toggle só se delta <10% da variância (D13; evidência C9).
- Cenário 2 (M2/M4): MIDI-in real (MPK, tecla pressionada pelo Maintainer) → som: e2e nominal ≤10 ms, p99 ≤16 ms, teto 20 ms (hipóteses); medir p50/p99 sobre N≥1.000 eventos.
- Cenário 3 (M3): render denso (carga sintética de notas; alvo: 60 fps com p99 ≤14 ms de frame) — **critério de eliminação do render definido antes do M3** (ex.: se egui não sustentar, trocar a pintura mantendo rp-render).
- Cenário 4 "pianista mais rápido" (M4+): rampa 100→5.000 ev/s via loopback virtual: 0 perda, fila bounded, latência estável.
- Cenário 5 "orquestra virtual" (M4+): 16 canais × 16→128 vozes, soundfont fixo: CPU %, RSS, underruns (meta binária: 0 em 10 min).

## Bancada B — Docker 4/6 GB (só throughput/memória)
- Cenários: catálogo/API do Laravel sob carga (req/s, p50/p99, RSS), processamento de fila de fatos, parse/aggregate de 1.000+ eventos no Rust side-by-side com PHP (benchmark comparativo permitido pela premissa).
- Métricas: cgroup (RSS/limites), `cpu.stat` (throttling), contadores internos da fila; relógio monotônico do processo.
- **Fora de escopo em Docker**: latência musical e2e (áudio null não mede; timers de VM degradados ~0,5–1 ms) e vozes/síntese audível.
- Armadilha de RAM: PHP-FPM + Rust + dados no mesmo 4/6 GB — medir cada lado isolado antes do conjunto.

## Benchmark PHP × Rust (permitido pela premissa)
- Domínio compute: parse+aggregate de 10.000 eventos MIDI → estatísticas (Rust binário vs script PHP): tempo total, RSS.
- Domínio API: endpoint de catálogo (Laravel) vs endpoint equivalente em Rust (se existir): req/s e p99 sob carga.
- **Proibição**: comparar GC do PHP com garantias real-time do Rust como se fossem a mesma métrica — resultado documenta apenas a fronteira por domínio de carga (não é ranking de linguagens).

## Publicação dos resultados
- Toda medição vai para `docs/planning/benchmarks/` com data, hardware (D14 XXX), versão de tudo, e rotulada ASPIRAÇÃO→MEDIDA.
