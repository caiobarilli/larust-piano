> **Idioma:** [Français](../../../fr/planning/grill-002/09-maintainer-approval.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-002/09-maintainer-approval.md) · [繁體中文](../../../zh-TW/planning/grill-002/09-maintainer-approval.md)

# GRILL 002 — Aprovações pendentes do Maintainer

Nada abaixo está aprovado. Marque ✔/✘ ou responda nos XXX.

## Bloqueantes de implementação
| # | Decisão | Recomendação da mesa | Sua aprovação |
|---|---|---|---|
| A1 | D1: portfólio não-comercial AGORA; BASS vetado ESTRATEGICAMENTE (não legalmente) | Sim/Não | XXX |
| A2 | D2: jogo em janela NATIVA Rust (egui/eframe); Laravel só plataforma web | Sim/Não | XXX |
| A3 | D3: FluidSynth 2.4.8 via DLL (LGPL, link dinâmico) como motor v1; oxisynth = experimento condicionado à T5; TinySoundFont eliminado | Sim/Não | XXX |
| A4 | D4: midir (WinMM) na v1 | Sim/Não | XXX |
| A5 | D5: latência só em bare metal; Docker só throughput/memória | Sim/Não | XXX |
| A6 | D6: Windows-only v1; mobile hipótese congelada até verificar midir-Android | Sim/Não | XXX |

## Scoping v1
| # | Decisão | Recomendação | Aprovação |
|---|---|---|---|
| A7 | D7: labels v1; partitura fase 2 | Sim/Não | XXX |
| A8 | D8: teclado iluminado fase 2 (highlight na tela na v1) | Sim/Não | XXX |
| A9 | D9: 1 SF2 embutido (+verificar licença do SF2); usuário fase 2 | Sim/Não | XXX |
| A10 | D11: 3 métricas (ritmo, melodia, total) | Sim/Não | XXX |
| A11 | D12: pipe cancelado; contrato = 2 endpoints HTTP JSON | Sim/Não | XXX |
| A12 | D13: timeBeginPeriod default ON, A/B antes de descartar | Sim/Não | XXX |

## Informações pessoais/estratégicas (XXX — só você responde)
| # | Pergunta | Por que importa |
|---|---|---|
| XXX-1 | D14: hardware do notebook de desenvolvimento (CPU/RAM/áudio)? | Calibração das hipóteses D10 |
| XXX-2 | Intenção real de comercializar no horizonte do projeto? | Se sim, reabrir avaliação de licenças (BASS preços, LGPL e comercial) |
| XXX-3 | Progresso offline na v1: fila append-only + sync (recomendado) ou somente-online (mais simples ainda)? | Persistência (X5/X6) |
| XXX-4 | Autenticação de perfis no Laravel (contas?) ou perfis locais anônimos? | Segurança/escopo M5 |
| XXX-5 | Provedor de CI hospedado de preferência? | Pipeline (07) |
| XXX-6 | Aceita desenhar/usar soundfont FluidR3_GM após verificação de licença, ou indica outro SF2? | D9 |
| XXX-7 | O milestone M2 pode depender de você para testes físicos (horário/participação)? | Bancada A |

## Ordem sugerida de resolução
A1 → A2 → A3 (com verificação T5 se oxisynth for preferido) → A4–A6 → scoping → XXX-1..7. Com A1–A6 aprovados, o M0 pode começar em nova rodada (EXEC).
— OpenCode — GLM-5.3 Flash
