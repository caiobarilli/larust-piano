> **Idioma:** [Français](../../../fr/planning/grill-001/01-midi.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-001/01-midi.md) · [繁體中文](../../../zh-TW/planning/grill-001/01-midi.md)

# GRILL 001 — MIDI Engineer (propostas)

Status: proposta (não decisão). Evidências: docs/research/synthesia/01-midi.md, 07-architecture-map.md, 08-deep-analysis-recon009.md; validação MIDI real (Win11 24H2).

## Validação MIDI real (confirmada pelo coordenador)
- AKAI MPK Mini Mk II: USB `VID_09E8&PID_0045` interface MI_01, Status OK, driver Microsoft USB MIDI class-compliant (versões 10.0.26100.x).
- Windows MIDI Services (MIDI 2.0/WinRT) ativo: endpoint `MidiEndpoint` "MPK Mini Mk II" (`SWD\MIDISRV\MIDIU_KSA_…`) + 2 endpoints MMDEVAPI.
- WinMM: 1 porta IN ("MPK Mini Mk II"), 2 portas OUT ("Microsoft GS Wavetable Synth", "MPK Mini Mk II").
- Capacidade de receber eventos: porta de entrada existente; teste com tecla pressionada depende do Maintainer.

## Propostas
1. **Camada de abstração própria (trait Rust)** `MidiBackend`: `enumerate()`, `open_in(id)`, `open_out(id)`, `poll()`/callback, `send()`, `close()`; ids estáveis (VID/PID+interface) para persistir seleção; um único tipo `MidiEvent` no contrato — backends só traduzem.
2. **Múltiplos backends por característica, fallback em runtime** (espelha os 3 back-ends do Synthesia — doc 01):
   - WINMM (`midiIn*/midiOut*`): latência de callback baixa, API estável, sync `timeBeginPeriod`; API C antiga, callbacks reentrantes.
   - WinRT (`MidiEndpoint`): descoberta rica, MIDI 2.0 futuro; MIDI Services já ativo no host.
   - Cross-platform (candidato: bindings tipo `midir` ou wrapper próprio): requisito se macOS/Linux entrar.
   - Síntese interna: eventos do MIDI-in também alimentam o motor de áudio (equivale a `MidiCommOutBass`).
   - Critérios de seleção: latência medida, esforço unsafe, manutenção, hot-plug, licença, MIDI 2.0 real.
3. **Modelo de eventos mínimo**: `MidiEvent { tick_µs: u64, channel: u8, kind }`, `kind ∈ {NoteOn{note,velocity}, NoteOff{note}, Control{cc,value}, ProgramChange{program}}`. Acordes = NoteOns simultâneos (não tipo "acorde"); pedais = CC 64/66/67 crus + helpers.

## Justificativas + evidências
- Synthesia usa o mesmo desenho: 3 back-ends atrás de `MidiComm/In/Out/OutWindows/OutBass` (doc 01/07).
- Wrapper WinRT do Synthesia tem exports estreitos (`winrt_open_midi_in_port`, `port_count`, `port_is_bluetooth`) — contrato de porta pequeno basta; descoberta (SETUPAPI/CFGMGR32) separada da porta (doc 07 fluxo 1).
- CC entra no caminho de eventos do BASSMIDI (doc 02) — pedais via mesmo canal de eventos.
- Relógio QPC compartilhado entre host e wrapper (doc 08, C15) — timestamps no evento, não no backend.

## Riscos
- Latência WINMM callback vs WinRT (threads distintas): medir antes de escolher (hipótese: diferença <10 ms irrelevante).
- Hot-plug: sem evidência de como o Synthesia trata; proposta de re-enumeração no erro.
- Bibliotecas Rust de MIDI: manutenção/unsafe variam; binding próprio WINMM é pequeno (~10 funções).

## Divergências previsíveis
- v1 com 1 backend (WINMM) vs o conjunto de 3 do Synthesia (cada backend custa teste).
- MIDI 2.0 (UMP) essencial? Nenhuma evidência do Synthesia; MPK é 1.0.

## Perguntas ao Maintainer
1. macOS/Linux no escopo da v1?
2. Falha de backend deve ser silenciosa ou visível na UI?
3. Teclado iluminado (MIDI-out) entra na v1?
