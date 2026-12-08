> **Idioma:** [Français](../../../fr/planning/grill-001/04-architecture.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-001/04-architecture.md) · [繁體中文](../../../zh-TW/planning/grill-001/04-architecture.md)

# GRILL 001 — Software Architect (propostas + revisão pós-crítica)

Status: proposta (não decisão). Stack central Laravel+Rust dada pelo Maintainer (não questionada). Evidências: docs 07, 00, 01, 02, 08.

## 1. Modularização Laravel ↔ Rust

| Responsabilidade | Lado | Base |
|---|---|---|
| Catálogo de músicas (import MIDI/MusicXML, metadados, busca) | Laravel | CRUD, storage; lição 10.8 (song list 100x) |
| Perfis, progresso, estatísticas (stat* do C16) | Laravel | persistência + telas web |
| Sessões de prática | Laravel | histórico |
| Tempo real: relógio, MIDI, síntese, avaliação nota-a-nota, render | Rust | latência/determinismo (C9/C15; síntese por evento doc 02) |

**Fronteiras (critérios, não escolha final)**: FFI descartado por acoplar crash domains (síntese pode derrubar o web server); named pipes/binário para streams de eventos; gRPC overkill na v1. Tiebreaker: latência+backpressure → pipe; CRUD → HTTP do Laravel. *(Crítica T8: se a UI do jogo for web, "facade Rust com poucos comandos" vira um protocolo de verdade — documentá-lo ou adotar RPC formal; bloqueia a fronteira principal.)*

**"Facade Rust"**: poucos comandos (init, load_song, start, stop, event_in, state_out) — espelha os contratos estreitos do Synthesia (GetProcAddress por símbolo, C13).

## 2. Ciclo de vida de eventos → módulos (contratos recriados, não código)
1. `midi-input` (Rust): discovery + callbacks → `MidiEvent` único; trait `MidiBackend`.
2. `sequencer` (Rust): tracks/markers → agenda por tick; **trait Clock injetável** (a derivação do relógio é lacuna aberta no Synthesia — doc 07 lacuna 3; a nossa fica: QPC monotônico comanda, posição do stream corrige — decisão da crítica T2, respaldada em C15).
3. `synth-out` (Rust): eventos → motor de síntese (BASSMIDI vs lib SF2 Rust = decisão aberta, licença).
4. `evaluator` (Rust): esperado×realizado → fatos agregados por fim-de-frase (não por nota).
5. `progress` (Laravel): consome fatos, persiste, exibe.

## 3. Testabilidade
- Relógio injetável (trait Clock); MIDI loopback/scriptado (Synthesia não expõe — nós deveríamos); renderer offscreen (superfície abstraída desde o dia 1); synth headless com degradação graciosa (C13); evaluator com casos MIDI fixos → fatos esperados.

## 4. Portabilidade (condicionar já)
Traits sobre: descoberta de dispositivos (`DeviceEnumerator` — SetupDi/CM_* é C7), backends MIDI, saída de áudio, Clock, superfície de render. GDI+/WGL ficam no back-end, nunca no domínio.

## 5. Cortes de complexidade na v1 (anti-Synthesia)
1 backend MIDI + loopback (não 3); fail-fast de synth (o gating fino do C13 é fase 2); 1 SF2 embutido (sem FontInitUser); sem Bluetooth (`is_bluetooth` cortado); sem rede/store (H2/H3 cortados); 3–4 métricas de perfil (ritmo, melodia, total) — o C16 informa schema, não UI.

## Riscos
- Duplicação do modelo musical PHP↔Rust pode divergir → contrato único versionado, gerado do Rust.
- Fronteira errada cedo = reescrita → PoC de pipe com latência medida antes de fixar.
- Licença do motor de síntese indecida (BASS pago; oxisynth LGPL-derivado NÃO verificado — crítica T5).

## Perguntas ao Maintainer
1. UI do jogo: janela nativa (Rust) ou web? — BLOQUEIA a fronteira principal.
2. Motor de síntese: BASS (licença) ou lib SF2 (verificar licença do oxisynth antes)?
3. PoC de pipe com latência medida antes de decidir IPC?
4. v1: quantas métricas de perfil obrigatórias?
