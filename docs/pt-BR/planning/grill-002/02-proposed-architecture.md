> **Idioma:** [Français](../../../fr/planning/grill-002/02-proposed-architecture.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-002/02-proposed-architecture.md) · [繁體中文](../../../zh-TW/planning/grill-002/02-proposed-architecture.md)

# GRILL 002 — Arquitetura proposta

Premissas: PHP fora da aplicação (Laravel = plataforma web separada por processo); implementação própria; simplicidade; mobile futuro condicionado (não premissa ativa).

## Workspace Rust (app desktop nativo, um binário)

| Crate | Responsabilidade | Decisões vinculadas |
|---|---|---|
| `rp-core` | `MidiEvent` + máquina de estado de notas/pedal (CC64/66/67) + `evaluator` (esperado×realizado → fatos) + **trait `Clock`** (QPC-style comanda; posição do stream só corrige) | D10, D11; lacuna 3 do doc 07 do Synthesia = nossa escolha explícita |
| `rp-midi` | **trait `MidiBackend`** (enumerate/open_in/open_out/send/close) + backend midir-WinMM + loopback scriptado (teste) | D4, D6 |
| `rp-synth` | **trait `SynthEngine`** (init/version, load SF2, feed eventos, render bloco, headless/null) + FluidSynth-DLL (link dinâmico) + null headless (fail-fast, conceito C13) | D3, D9, D13 |
| `rp-render` | Cena DESCRITA como dados (camadas: fundo→notas→teclado→labels) + culling temporal + batching → consumida pelo egui; testável offscreen | D2, D7; critério de eliminação de render escrito antes do M3 |
| `rp-app` | Janela egui/eframe, config local, glue, M0–M5 | D2 |

## Plataforma Laravel (separada por processo)
- Catálogo de músicas (import MIDI; MusicXML fase 2), perfis, progresso — verdade autoritativa em SQL.
- Contrato com o app: **2 endpoints HTTP JSON versionados** (campo `v`): GET catálogo/perfis; POST fatos de sessão (idempotente, dedup por `session_id`, no fim da prática). Nada de tick-por-nota na rede.
- **Offline**: fila local APPEND-ONLY de fatos brutos + sync quando online. SEM cache de leitura e SEM SQLite como segunda verdade (corte X5/X6 do DA 2 — simplicidade).

## Fluxos principais
1. Dispositivo (MPK, WinMM via midir) → `MidiEvent` → estado notas/pedal → `evaluator`/`synth-out` (FluidSynth) → cpal (saída) — tudo no processo Rust, threads separadas por domínio (áudio/render/MIDI), fila lock-free SPSC entre MIDI e áudio.
2. Render: `Clock` → cena (culling por janela temporal) → egui pinta → VSync do backend com fallback por timer.
3. Fim de sessão: fatos → POST Laravel (online) ou fila local (offline) → progresso/telas web.

## Persistência
- Autoritativa: Laravel+SQL (catálogo, perfis, progresso).
- App: config local (dispositivo, preferências, caminho de SF2 override) + fila offline append-only.

## Segurança (portfólio público)
- Sem credenciais embutidas; sem telemetria; downloads do catálogo via HTTPS do próprio domínio; sem mecanismo de ativação (não-comercial); atualização do app: fora da v1 (instalação manual). `Session/ID` gerado no app; nenhum dado pessoal além de alias de perfil escolhido pelo usuário.

## Testabilidade
- `Clock` fake no CI; loopback MIDI scriptado; synth headless (null); cena descrita como dados → assert offscreen; evaluator com casos MIDI fixos (incl. pedal CC64 sustentado — correção da crítica A5).
- CI não toca a MPK nem Docker de latência — fica para a máquina do Maintainer (08).
