> **Idioma:** [Français](../../../fr/planning/grill-001/06-critical-review.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-001/06-critical-review.md) · [繁體中文](../../../zh-TW/planning/grill-001/06-critical-review.md)

# GRILL 001 — Devil's Advocate (crítica consolidada)

Fontes: propostas dos 5 especialistas (01–05) + tensões T1–T8 do coordenador.

## Ataques severos (verificados contra evidências)

1. **T2 RESOLVIDA POR EVIDÊNCIA — contra o Perf Eng.** O relógio do Synthesia é QPC (C15, compartilhado com win10-midi.dll); a ligação UI↔posição-do-BASS é lacuna 3 do doc 07 (NÃO observada). "Áudio é a fonte da verdade do tempo" = hipótese sem evidência. Sobrevive: **relógio QPC monotônico comanda; posição de stream corrige** (formulação do Graphics).
2. **Metas de latência incoerentes entre si.** Buffer 5–10 ms (Audio) + frame 16,6 ms (Graphics) já consomem o e2e ≤10 ms; vozes 64 (Perf) vs 128 (Audio) — dois números, zero medidas. Metas sem bancada = prosa. → Rebaixadas a aspirações (05); benchmark bare-metal vira pré-requisito.
3. **Docker como bancada de latência se autodestrói (T6).** O próprio Perf Eng admite timers degradados e áudio null em VM — e depois propõe validar p99 ≤1 ms lá. Docker vale só para throughput/memória. Latência = bare metal Windows.
4. **T5 = risco legal não verificado.** oxisynth é tradução/reimplementação de FluidSynth (LGPL); se obra derivada, herda obrigações. Ninguém abriu o repositório. Padrão duplo: "veto provável ao BASS" teve diligência; o candidato preferido não teve. → decisão bloqueada até verificação.
5. **"Acordes = NoteOns simultâneos" é modelo ingênuo.** O Synthesia usa MidiState/Track/Event/Channel COM ESTADO (C6): nota sustentada por pedal CC64 não é "simultânea". Melody practice e evaluator precisam de semântica de nota com estado. → MidiEvent mínimo mantido, mas com máquina de estado de notas/pedal acima dele (não coalescência temporal).
6. **timeBeginPeriod: a hipótese do Audio contradiz a evidência.** C9 mostra que o Synthesia USA timeBeginPeriod. Descartá-lo antes de medir = apostar contra a única evidência disponível. → manter até medição.
7. **4 candidatos de renderização sem critério de eliminação** = procrastinação. → o Maintainer elimina com critérios do doc 03 (3).
8. **"Facade Rust com poucos comandos" + UI web = reinvenção de RPC.** Se Laravel/web controla a sessão (T7/T8), pipes com marshalling manual custam a complexidade do gRPC sem os benefícios. → fronteira bloqueada até decidir janela nativa vs web.

## O que sobreviveu (atacado e de pé)
- Trait MidiBackend + ids estáveis + loopback de teste (espelha C6 — 3 back-ends atrás de MidiComm*).
- Degradação graciosa + version gate do synth (C13).
- PHP fora do caminho de áudio; hot path sem alocação por evento (por princípio).
- Relógio injetável + MIDI loopback + renderer offscreen (única testabilidade concreta proposta).
- Pipeline em camadas + culling temporal (estrutura, não implementação).
- Cortes v1 do Architect (anti-complexidade).

## Contradições entre especialistas (registro)
- 64 vs 128 vozes (Perf vs Audio) — aberta.
- WinRT-preferido (MIDI) vs 1-backend-v1 (Architect) — crítica arbitrou o piso WINMM como consistente com "fallback"; decisão final = Maintainer (T1).
- tick_µs vs posição-de-stream (T3) — ambos hipóteses (lacuna 3 do doc 07); exige um decisor único.
- "Áudio fonte de verdade" (Perf) × "áudio corrige" (Graphics) — resolvida pela evidência (1).

## Decisões que a crítica empurra ao Maintainer
1. Verificar licença/completude do oxisynth ANTES de qualquer compromisso com SF2 em Rust — ou assumir FFI FluidSynth (LGPL) de cara.
2. T1: um backend na v1 — WINMM (universal) ou WinRT — e queimar a hipótese multiplataforma.
3. T8/T7: janela nativa vs web — bloqueia a fronteira Laravel↔Rust; se web, "poucos comandos" vira protocolo documentado.
4. Bancada bare-metal Windows + MIDI físico = pré-requisito de qualquer meta de latência.
5. timeBeginPeriod: medir antes de descartar.
