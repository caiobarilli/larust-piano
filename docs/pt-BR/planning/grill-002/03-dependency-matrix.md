> **Idioma:** [Français](../../../fr/planning/grill-002/03-dependency-matrix.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-002/03-dependency-matrix.md) · [繁體中文](../../../zh-TW/planning/grill-002/03-dependency-matrix.md)

# GRILL 002 — Matriz de dependências (verificação oficial 04/12/2026)

Fontes: crates.io/GitHub/sites oficiais, via Dependency Matrix Engineer. Itens NÃO VERIFICADOS estão marcados — não tratá-los como fatos.

| # | Dependência | Versão | Licença | Maturidade | Risco | Nota |
|---|---|---|---|---|---|---|
| 1 | midir | 0.11.2 (25/11/2026) | MIT | Alta (desde 2015, ativo) | Baixo | WinMM/WinRT/CoreMIDI/ALSA/JACK/WebMIDI; Android: NÃO VERIFICADO |
| 2 | cpal | 0.18.2 (16/08/2026) | Apache-2.0 | Alta (RustAudio) | Baixo | ASIO opcional exige SDK Steinberg; Android via oboe |
| 3 | wgpu | 30.0.2 (12/11/2026) | MIT OR Apache-2.0 | Alta (churn ~2–3 meses) | Médio | Over-engineering para 2D simples; MSRV 1.87 |
| 4 | rust-sdl2 | 0.39.0 (18/11/2026) | MIT (bindings); SDL2 zlib | Alta | Baixo | `bundled` exige CMake/Ninja no Windows |
| 5 | egui | 0.38.0 (01/12/2026) | MIT OR Apache-2.0 | Alta (breaking changes entre minors) | Baixo | eframe cobre janela+render (glow/wgpu) |
| 6 | oxisynth | 0.1.0 (25/05/2025) | **LGPL-2.1** | Baixa-média (0.1.x, mantenedor único; usado por Neothesia/xsynth) | Médio-alto | LGPL estático exige fontes+relink; T5 (obra derivada de FluidSynth) NÃO liquidada no código |
| 7 | FluidSynth | 2.5.2 / série estável 2.4.8 | LGPL-2.1-or-later | Muito alta | Baixo com link dinâmico | Via DLL: uso permitido mesmo em produto fechado (citar LGPL + permitir substituição) |
| 8 | TinySoundFont | sem versão numerada | MIT | Média | Baixo (técnico) | Sem reverb/chorus embutidos; DSP simplificado → **ELIMINADO por qualidade** |
| 9 | windows-rs | 0.62.2 | MIT OR Apache-2.0 | Alta (Microsoft) | Baixo | WinRT MIDI 1.0 OK; **MIDI Services novos (Midi2): SEM crate hoje** |
| 10 | BASS/BASSMIDI | 2.4.16 | Proprietária | Alta (fechada) | Alto p/ comercial futuro | Grátis confirmado SÓ não-comercial; preços NÃO VERIFICADOS (formulário) |
| 11 | serde / serde_json | serde 1.x | MIT OR Apache-2.0 | Alta | Baixo | Contrato HTTP JSON versionado |
| 12 | FluidR3_GM.sf2 (candidato a embutir) | — | **NÃO VERIFICADO** | — | — | Pendência obrigatória antes de embutir (D9) |

## Combos recomendados
- **MIDI**: midir (MIT) com WinMM na v1. **Saída**: cpal (Apache-2.0). **Render**: egui/eframe (MIT/Apache). **Síntese**: FluidSynth-DLL (LGPL, link dinâmico) com `trait SynthEngine`; oxisynth = experimento M2 condicionado à T5. **Contrato**: serde_json.
- Combo todo-permissivo alternativo (se LGPL for vetado pelo Maintainer): TinySoundFont — **descartado por qualidade nesta rodada**; restaria síntese própria (custo alto) — decisão XXX.

## Pendências de verificação
1. T5: ler o repo do oxisynth (derivação de FluidSynth + completude).
2. Licença do SF2 a embutir (D9).
3. midir-Android (D6/mobile).
4. Preços BASS (só relevante se o veto estratégico for reconsiderado).
