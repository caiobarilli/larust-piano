> **Idioma:** [Français](../../../fr/planning/grill-001/07-open-decisions.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-001/07-open-decisions.md) · [繁體中文](../../../zh-TW/planning/grill-001/07-open-decisions.md)

# GRILL 001 — Decisões abertas (para o Maintainer)

Nenhuma decisão arquitetural definitiva foi tomada nesta sessão (restrição). Lista priorizada.

## Bloqueantes (decidem antes de qualquer implementação)

| # | Decisão | Opções | Recomendação da mesa | Resolução? |
|---|---|---|---|---|
| D1 | **Produto comercial?** | comercial / não-comercial / indefinido | define licenças de TODOS os motores (BASS pago; FluidSynth LGPL; oxisynth LGPL?) | PENDENTE |
| D2 | **UI do jogo: janela nativa Rust ou web?** | nativa / web / híbrida | crítica: se web, a "facade Rust" vira protocolo formal — documentar | PENDENTE (bloqueia fronteira Laravel↔Rust) |
| D3 | **Motor de síntese** | BASS (FFI) / oxisynth / FluidSynth FFI / TinySoundFont / própria | MAS antes: **verificar licença real do oxisynth** (T5, risco legal) | PENDENTE (depende de D1) |
| D4 | **Backend MIDI da v1** | WINMM / WinRT / cross-platform | crítica arbitrou piso WINMM como consistente; Synthesia mantém 3 atrás do trait | PENDENTE |
| D5 | **Bancada de benchmark** | bare metal Windows (latência) + Docker 4/6 GB (só throughput/memória) | consenso pós-crítica: latência NÃO se mede em Docker | PENDENTE |

## Importantes (definem escopo da v1)

| # | Decisão | Pergunta de origem |
|---|---|---|
| D6 | macOS/Linux no escopo da v1? | MIDI Eng / Graphics |
| D7 | Labels/partitura no MVP? | Graphics |
| D8 | Teclado iluminado (MIDI-out) no v1? | MIDI Eng (Synthesia tem MidiCommOutWindows) |
| D9 | Soundfonts do usuário = requisito? Ou SF2 embutido? | Audio Eng |
| D10 | Latência alvo e2e: 10 ms ou abaixo (backend exclusivo)? | Audio/Perf |
| D11 | Métricas de perfil na v1 (3–4 propostas: ritmo/melodia/total) | Architect (C16 informa schema) |
| D12 | Aceita PoC de IPC (pipe) com latência medida antes de fixar? | Architect/Perf |
| D13 | timeBeginPeriod: medir antes de descartar? | crítica T6 (C9 = evidência de uso) |
| D14 | Hardware mínimo alvo? | Perf Eng |

## Lacunas de conhecimento que impedem decisões
- Semântica do relógio musical do Synthesia (lacuna 3 doc 07) — nossa escolha fica: QPC comanda, stream corrige.
- Uso de áudio como "fonte de verdade" — refutado como evidência, existe só como hipótese.
- Licença/origem do oxisynth — NÃO verificada nesta sessão (ninguém abriu o repo).
- Vozes simultâneas reais do BASSMIDI no hardware alvo — sem medida.
- Como o Synthesia trata hot-plug de dispositivos — sem evidência.

## Pendências de investigação (próximas Grill Sessions)
1. Benchmark físico MIDI→som com a MPK (requer participação do Maintainer para tocar teclas).
2. Verificação de licença dos candidatos de síntese (D3).
3. PoC de IPC (D12) com metas do 05.
4. Avaliação dirigida do Synthesia: comparação esperado×realizado (evaluator) — descompilação autorizada pendente de nova rodada.
