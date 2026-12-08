> **Idioma:** [Français](../../../fr/planning/grill-001/00-summary.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-001/00-summary.md) · [繁體中文](../../../zh-TW/planning/grill-001/00-summary.md)

# GRILL 001 — Sumário consolidado

Data: 2026-12-04 | Coordenador: OpenCode — GLM-5.3 Flash | Modelos: 100% `opencode-go/glm-5.3-flash` (verificado via catálogo `opencode.models`, status "active"; sem fallback).

## Participantes
MIDI Engineer, Audio Engineer, Graphics Engineer, Software Architect, Performance Engineer (subagentes `general`, todos GLM-5.3 Flash) + Devil's Advocate (rodada de crítica) + coordenador. Todos estudaram `docs/research/synthesia/` (RECONs 001–009) antes de propor.

## Validção MIDI real (executada antes da delegação — Windows 11 24H2)
- AKAI MPK Mini Mk II: USB `VID_09E8&PID_0045` (interface MI_01), Status OK, driver Microsoft USB MIDI class-compliant.
- Windows MIDI Services (MIDI 2.0/WinRT) ativo no host (endpoint MidiEndpoint + 2 endpoints MMDEVAPI).
- WinMM: 1 IN ("MPK Mini Mk II"), 2 OUT ("Microsoft GS Wavetable Synth", "MPK Mini Mk II").
- Capacidade de receber eventos: porta de entrada existente e habilitada. Teste de evento real (tecla pressionada) requer participação do Maintainer — não necessário nesta rodada.

## Consensos técnicos (sobreviveram à crítica)
1. **Divisão de responsabilidades**: Laravel = catálogo, perfis, progresso, estatísticas, API web; Rust = tempo real (MIDI, síntese, relógio, render, avaliação) e hot path sem PHP (GC proibido no caminho de áudio; comunicação por fila idempotente).
2. **Contrato único de evento MIDI** (`MidiEvent`) + trait de backend + back-end de loopback para testes; máquina de estado de notas/pedal ACIMA do contrato de eventos (correção da crítica — "acorde" não é coalescência temporal).
3. **Relógio**: monotônico (QPC-style) injetável comanda; posição do stream de áudio corrige (não comanda) — resolução por evidência (C15; lacuna 3 do doc 07).
4. **Síntese por eventos** com SF2/SF3, built-in synth substituível com degradação graciosa e version gate (conceito C13).
5. **Render em camadas + culling temporal + batching**; cache de texto; catálogo fora do frame path (lições públicas 10.9/10.8); 60 fps com VSync condicional + fallback.
6. **Testabilidade**: relógio injetável, MIDI loopback, renderer offscreen, synth headless.
7. **Cortes anti-complexidade v1**: 1 backend MIDI, fail-fast de synth, 1 SF2, sem Bluetooth/rede/MIDI 2.0, 3–4 métricas de perfil.
8. **Benchmarks**: latência em bare metal Windows com MIDI físico; Docker 4/6 GB apenas para throughput/memória.

## Divergências (não resolvidas — ver 07-open-decisions.md)
- 64 vs 128 vozes; WinRT vs WINMM na v1 (T1); tick_µs vs posição-de-stream como âncora (T3); janela nativa vs web para o jogo (T8, bloqueia fronteira); "áudio fonte de verdade" (rebaixado a hipótese pela crítica).

## Propostas arquiteturais (consolidado)
Módulos Rust: `midi-input`, `sequencer` (trait Clock), `synth-out`, `evaluator` → fatos agregados → Laravel `progress`. Facade Rust de poucos comandos; IPC por pipe/binário com PoC de latência antes de fixar; gRPC/FFI descartados na v1 (com ressalva T8).

## Riscos e bloqueadores
- **Risco legal**: licença do oxisynth NÃO verificada (T5) — bloqueia a escolha do motor de síntese (D3).
- **BASS**: licença comercial-paga — provável veto (depende de D1).
- **Metas de latência**: sem bancada bare-metal são aspirações (D5).
- **Fronteira Laravel↔Rust**: bloqueada por T8 (D2).
- Lacunas de conhecimento do Synthesia (render loop, evaluator, relógio musical interno) — doc 07/00.

## Decisões que exigem aprovação do Maintainer
D1–D14 em 07-open-decisions.md (4 bloqueantes: D1 comercial?, D2 UI nativa/web?, D3 motor de síntese pós-verificação de licença, D4 backend MIDI v1, D5 bancada).

## Consumo global da rodada
- Chamadas MCP REA: **0** (a rodada não usou REA; 1 chamada `opencode.models` para verificar modelo — não é REA).
- Subagentes: 6 (5 especialistas + 1 Devil's Advocate), todos GLM-5.3 Flash.
- Ferramentas locais (leitura): Get-PnpDevice/registry (MIDI), Add-Type winmm (enumeração de portas, somente leitura), escrita de 8 documentos.
- Tempo: ~50 min de 60. Tokens: não mensuráveis internamente (contagem por chamadas/subagentes).
- Débito do RECON 009 (~74/60 chamadas) não repetido: esta rodada consumiu zero chamadas REA.

## Documentos produzidos (docs/planning/grill-001/)
00-summary.md | 01-midi.md | 02-audio.md | 03-graphics.md | 04-architecture.md | 05-performance.md | 06-critical-review.md | 07-open-decisions.md

Os subagentes propõem. O coordenador consolida. O Maintainer decide.
PARE — aguardando o Maintainer.
— OpenCode — GLM-5.3 Flash
