> **Idioma:** [Français](../../../fr/planning/grill-002/05-performance.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-002/05-performance.md) · [繁體中文](../../../zh-TW/planning/grill-002/05-performance.md)

# GRILL 002 — Performance Engineer (refinamento pós-crítica + premissas novas)

Status: proposta. Nenhum número é vinculável antes de MEDIDA (bancada). Premissas: portfólio não-comercial; PHP separado por processo (pode ser benchmark); Docker 4–6 GB cenário candidato; AKAI MPK Mk II real disponível.

## 1. Decisões

| D# | Decisão | Justificativa |
|---|---|---|
| D5 | Benchmark em DUAS bancadas: (a) bare metal Windows + MPK real → latência/underruns/vozes; (b) Docker 4/6 GB → SOMENTE throughput/memória/carga (PHP-FPM+Rust side-by-side) | Crítica T6: timers degradados (~0,5–1 ms) e áudio null em VM invalidam latência; Synthesia usa timeBeginPeriod (C9) → sensível a timer real |
| D10 | Orçamento e2e POR PARTES (frame é thread paralela, não compete): MIDI-in→evento ≤1 ms + agenda→síntese ≤1 ms + buffer áudio ≤8 ms = **e2e nominal ≤10 ms; p99 ≤16 ms (1 frame); teto absoluto 20 ms** | GRILL 001 admitia buffer+frame competindo pelo mesmo orçamento — corrigido; ≥10 ms é perceptível por músicos (consenso de latência musical) |
| D13 | timeBeginPeriod: protocolo A/B ANTES de descartar (ver §2.3) | Evidência C9: Synthesia USA; descartar sem medir = apostar contra a única evidência |
| D14 | Fronteira de benchmark: comparar por DOMÍNIO de carga, nunca GC↔real-time | Ver §4 |

## 2. Benchmarks

**2.1 Bancada (a) bare metal — latência (única fonte de metas de tempo).** Rolamento:
1. **Calibrar o instrumento primeiro**: MPK→PC tem latência própria de USB (~1–3 ms típico); medir com gravador/áudio-de-resposta ou loopMIDI baseline. Toda meta e2e **subtrai** a latência do controlador (senão a culpa é do app).
2. **MIDI-in→evento**: MPK real + callback timestamped (QPC no entrypoint); p50/p99 sobre 10 min de toque espontâneo + máquina de rajadas (humano + script injetando via loopback virtual no segundo "porta").
3. **e2e audível**: humano toca, medição por splitter de áudio hardware (Saída→entrada de captura) OU método de dois timestamps (evento→callback do synth→contador de underrun); sessões de 10 min; registro de underruns.
4. **Cenário B vozes**: 16 canais × 16→128 vozes, soundfont fixo; CPU %, RSS, underruns → fecha DIVERGÊNCIA 64 vs 128 com número.
5. **Participação humana obrigatória**: 3 sessões de ~10 min (dono do MPK) + sensação subjetiva registrada (nota antes/depois do Beat do áudio). Sem humano, sem meta de "jogável".
6. **timeBeginPeriod A/B (D13)**: mesmo binário, 2 execuções de 60 s, ON vs OFF; métricas = jitter de wakeup agendado (Sleep/await de 1 ms, histograma), jitter do callback MIDI-in, e2e p99. Regra: descartar só se delta p99 < ruído da própria variância (<10% relativo). Nota Win10 2004+: comportamento de timer por-processo mudou — medir no Windows alvo real.

**2.2 Bancada (b) Docker 4/6 GB — throughput/memória/carga (NUNCA latência).**
Cenários que fazem sentido: **catálogo/API** (req/s, p50/p99 HTTP — latência de request é carga, não real-time), **fila de eventos** (ev/s sustentado, RSS, perdas), **memória** (RSS/cgroup de PHP-FPM vs processo Rust side-by-side). **Por que NÃO áudio/latência**: sem dispositivo de áudio real no container (áudio null = não mede e2e), timer de VM degrada resolução (~0,5–1 ms) e vCPU scheduling introduz pausas imprevisíveis — medir p99 lá validaria um número falso. Áudio null serve apenas para throughput de eventos e contadores internos.

## 3. PHP vs Rust (design justo, permitido pelas premissas)
- **Tarefa 1 (compute)**: parse de 1.000 eventos MIDI + agregação de estatísticas (contagens por canal/nota). Rust (criterion) vs PHP 8 script; medir tempo total e RSS. Justo: mesmo arquivo de entrada, mesmo resultado.
- **Tarefa 2 (API de catálogo)**: mesmo endpoint (lista de músicas), PHP-FPM+opcache vs binário Rust; N req/s crescente (wrk/hey), medir p50/p99 e RSS.
- **NÃO comparar**: pausas de GC do PHP vs garantia real-time do Rust (domínios distintos); cold start de framework vs hot path de áudio; nem usar o resultado para mover o hot path para PHP — o resultado só documenta por que a fronteira é por processo+fila (05 GRILL 001 §3, mantida).

## 4. Metas revisadas (tabela única — todas ASPIRAÇÃO até bancada (a) rodar)

| Métrica | Meta | Status | Fonte/justificativa |
|---|---|---|---|
| MIDI-in→evento agendado | p99 ≤1 ms | ASPIRAÇÃO | típico de pipeline WinMM+USB; depende do A/B do D13 |
| e2e MIDI→áudio | ≤10 ms nominal; **p99 ≤16 ms; teto 20 ms** | ASPIRAÇÃO | orçamento por partes (D10); 8 ms buffer + ~2 ms pipeline |
| Frame 60 fps | ≤16,6 ms, p99 frame ≤14 ms | ASPIRAÇÃO | definição de 60 fps; thread paralela |
| Jitter do relógio (QPC) | ≤1 ms desvio/min | ASPIRAÇÃO | manter herança GRILL 001; validar com Clock fake |
| Vozes simultâneas | v1 = 64; medir 128 no Cenário B | ASPIRAÇÃO→MEDIDA | soundfont pesa mais que arquitetura; 64 é o piso conservador |
| Ráfaga MIDI | ≥1.000 ev/s, fila bounded, 0 perda | ASPIRAÇÃO | gerador determinístico (loopback) |
| Underruns | 0 em sessão de 10 min | ASPIRAÇÃO (binária) | bancada (a) com MPK |
| Throughput catálogo/API (Docker) | MEDIDA, sem meta prévia | MEDIDA pendente | reporta número, não valida meta |

## 5. Testes (resumo)
- **Unidades**: Clock trait + Clock fake (tempo determinístico, sem Sleep real); evaluator com casos MIDI fixos — incluindo pedal CC64 com estado (crítica A5: notas sustentadas ≠ simultâneas); fila SPSC property test (0 perda, ordem).
- **Integração**: MIDI loopback virtual (back-end de teste por trás do trait MidiBackend); áudio null sink com contadores de underrun.
- **Smoke offscreen**: render de frame com renderer fake — roda em CI.
- **CI**: unidades + integração virtual + smoke + benches de compute (Tarefa 1) opcional. **Só máquina do Maintainer**: tudo com MPK físico, A/B do D13, Cenário B de vozes, benches Docker 4/6 GB. MIDI físico NUNCA em CI.

## 6. Riscos
1. Latência própria do MPK contaminar o e2e → calibrar instrumento antes (§2.1.1) ou as metas ficarão sistematicamente piores que a realidade.
2. A/B do D13 exige sessões pareadas (mesma máquina, mesma carga de fundo) — execução descuidada produz ruído e conclusão falsa nos dois sentidos.
3. PHP-FPM + soundfont grande juntos podem estourar 4–6 GB — medir lados separadamente (herdado de T6/05).
4. Divergência 64/128 vozes só fecha com Cenário B rodado — não fechar antes do Maintainer fixar default 64.
5. Meta e2e ≤10 ms nominal depende do buffer escolhido (8 ms assumido); se o áudio exigir buffer maior em hardware do Maintainer, D10 recalibra — a hierarquia por partes sobrevive, o número não.

## XXX (perguntas ao Maintainer)
1. WASAPI ou ASIO como alvo no host? (define o buffer real por trás do "≤8 ms" do D10).
2. Aceita o protocolo de calibração do MPK como pré-requisito da sessão de medição?
3. Confirma que o benchmark Docker cobre só catálogo/API/fila (sem áudio) e que o resultado PHP-vs-Rust é documentação da fronteira, não insumo de reprojeto?
