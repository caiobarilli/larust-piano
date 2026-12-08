> **Idioma:** [Français](../../../fr/planning/grill-001/05-performance.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-001/05-performance.md) · [繁體中文](../../../zh-TW/planning/grill-001/05-performance.md)

# GRILL 001 — Performance Engineer (propostas + revisão pós-crítica)

Status: proposta. TODOS os números são alvos iniciais de conhecimento público, NÃO medidas.

## 1. Metas propostas (revisadas após crítica — T4)

| Métrica | Meta proposta | Status |
|---|---|---|
| MIDI-in → evento agendado | p99 ≤ 1 ms | aspiração; exige bancada bare-metal |
| MIDI-in → áudio e2e | ≤10 ms ideal / ≤20 ms p99 | aspiração; buffer 5–10 ms + frame 16,6 ms já competem pelo orçamento — reconciliar com Graphics (06) |
| Frame 60 fps | ≤16,6 ms; p99 ≤14 ms | aspiração |
| Jitter do relógio | ≤1 ms desvio/min | aspiração |
| Vozes simultâneas | **64 (Perf) vs 128 (Audio) — DIVERGÊNCIA aberta** | sem medida; soundfont pesa mais que arquitetura |
| Ráfaga MIDI | ≥1.000 ev/s, fila bounded, 0 perda | aspiração |
| Underruns | 0 em sessão de 10 min | meta binária |

*(Crítica: "metas sem bancada são prosa" — adotado: nenhum alvo é vinculável antes do benchmark físico.)*

## 2. Benchmarks
- **Cenário A "pianista mais rápido"**: gerador determinístico injeta rampa 100→5.000 ev/s por MIDI loopback; mede perda (in vs out), latência p50/p99 (injeção→callback), crescimento de fila.
- **Cenário B "orquestra virtual"**: 16 canais × 16→128 vozes, soundfont fixo; CPU %, RSS, underruns.
- **Docker 4/6 GB** (REVISADO — T6): válido APENAS para throughput/memória (áudio null, timers degradados em VM ~0,5–1 ms no WSL2). **Todo alvo de latência exige bare metal Windows com MIDI físico** — pré-requisito que nenhum dos 5 tinha no plano; incluído pela crítica.
- Métricas: RSS/cgroup, `cpu.stat`, contadores internos de fila/underrun; relógio monotônico do processo (nunca wall-time).
- Armadilha de RAM: PHP-FPM + soundfont grande juntos podem estourar 4–6 GB — medir lados separadamente.

## 3. PHP vs Rust (fronteira honesta)
- **Rust**: loop de áudio (nenhuma pausa imprevisível >~1 ms), agendamento MIDI, render 60 fps, síntese/vozes, hot path de notas. Critério: código que precise GARANTIR p99 sem pausa de runtime.
- **PHP/Laravel**: catálogo, API web, contas, CRUD, estatísticas (C16) — latência humana >100 ms aceitável.
- **Limite**: PHP não garante p99 sustentado <~10 ms (GC + request model). **Proibição de design: processo PHP nunca chama o thread de áudio sincronamente** — só fila de comandos idempotentes + eventos agregados de volta.

## 4. Conceitos do Synthesia a copiar (não código)
1. Cache de texto rasterizado (lição labels 10.9); 2. catálogo fora do frame path (10.8); 3. fila lock-free SPSC para eventos MIDI→áudio (C10: SRW/condvars/SList); 4. QPC monotônico como única fonte de tempo + timeBeginPeriod **até que se prove o contrário** (C9 evidencia uso no Synthesia; a hipótese de descartá-lo foi rebaixada pela crítica T6 — medir primeiro); 5. degradação graciosa (C13).

## 5. Armadilhas
- GC do PHP no loop de áudio: proibição estrutural (fronteira por processo+fila).
- Render nunca espera I/O (lição 10.8) — loads em threadpool.
- Sem alocação nova por evento/frame no hot path de áudio (pré-alocação de vozes/mensagens).

## Perguntas ao Maintainer
1. Backend de áudio alvo no host (WASAPI/ASIO?) — define a meta e2e.
2. Benchmark Docker mede latência? (crítica diz: não)
3. Aceita fronteira PHP↔Rust = processo separado + fila (custo de IPC)?
4. Hardware mínimo alvo?
