> **Idioma:** [Français](../../../fr/planning/grill-002/04-risk-register.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-002/04-risk-register.md) · [繁體中文](../../../zh-TW/planning/grill-002/04-risk-register.md)

# GRILL 002 — Registro de riscos

| ID | Risco | Prob. | Impacto | Mitigação proposta | Dono |
|---|---|---|---|---|---|
| R1 | **T5 (oxisynth LGPL/derivação)** mal resolvida força troca de motor no meio do roadmap | Média | Alto | `trait SynthEngine` + decisão ANTES do M2; oxisynth só como experimento | Maintainer |
| R2 | FluidSynth-DLL: distribuição da DLL + obrigações LGPL esquecidas | Média | Médio | Checklist de conformidade (citar LGPL, permitir substituição, distribuir DLL) no pipeline de release | Architect |
| R3 | Licença do SF2 embutido (FluidR3_GM) não verificada | Baixa | Alto | Verificar ANTES de embutir (D9); alternativa: outro SF2 com licença documentada | Maintainer |
| R4 | egui não aguenta cena densa (hipótese não medida) | Média | Médio | Critério de eliminação de render ESCRITO antes do M3; rp-render como dados permite trocar a pintura | Graphics |
| R5 | midir-Android inviável → mobile futuro comprometido | Desconhecida | Baixo (v1) | Verificação de 1 tarde antes de citar mobile em qualquer decisão (D6) | Architect |
| R6 | Latência real da MPK + driver WinMM > hipóteses (D10) | Média | Médio | Calibração M0 primeiro; buffer configurável; WASAPI exclusivo como fallback | Perf |
| R7 | timeBeginPeriod necessário e esquecido → jitter perceptível | Média | Médio | A/B pareado (D13) no M0; default ON até medir | Perf |
| R8 | Fila offline diverge do Laravel | Baixa | Médio | Append-only sem merge; dedup por session_id; sync só quando online | Architect |
| R9 | Scope creep (partitura, teclado iluminado, soundfonts de usuário, rede) | Alta | Médio | Roadmap com épicas explicitamente fase-2 (08) | Maintainer |
| R10 | FluidSynth no Windows: build/DLL da versão certa | Média | Médio | Usar builds oficiais; fixar versão 2.4.8 no release; pipeline valida presença da DLL | Infra |
| R11 | BASS reconsiderado sem diligência de preços | Baixa | Baixo | Só se D1 mudar para comercial: aí verificar preços antes (não verificados) | Maintainer |
| R12 | egui breaking changes entre minors travando upgrades | Média | Baixo | Fixar versão no lockfile; upgrade deliberado, nunca automático | Architect |

## Bloqueadores atuais (antes de implementar)
1. Aprovação do Maintainer nas recomendações D1–D14 (09-maintainer-approval.md).
2. Verificação T5 do oxisynth (só se Maintainer preferir oxisynth a FluidSynth).
3. Licença do SF2 a embutir (D9).
4. D14 (hardware mínimo) — XXX.
