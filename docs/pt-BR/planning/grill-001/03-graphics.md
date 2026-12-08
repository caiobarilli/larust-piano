> **Idioma:** [Français](../../../fr/planning/grill-001/03-graphics.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-001/03-graphics.md) · [繁體中文](../../../zh-TW/planning/grill-001/03-graphics.md)

# GRILL 001 — Graphics Engineer (propostas + revisão pós-crítica)

Status: proposta (não decisão). Evidências: docs 03, 04, 05, 08, 00.

## Propostas
1. **Pipeline em camadas** (back→front): fundo/pista → notas caindo → teclado → labels/feedback → UI. Duas famílias de render: cena de jogo (notas/teclado — retângulos) e texto/2D (labels, partitura) — espelha GL (cena) + GDI+ (texto) do Synthesia (C8).
2. **Culling temporal + batching**: só emitir notas na janela `t ∈ [now, now+janela]`; 1 quad instanciado por nota (cor/posição por atributo) — 1 draw call para notas + 1 para teclado.
3. **Temporal→espacial**: pixels por segundo (configurável; alternativa pixels/beat é hipótese nossa — o Synthesia não evidenciou o critério). `y = (t_nota − t_now) × px/s`.
4. **Frame**: alvo 60 fps (budget ≤16,6 ms); VSync condicional à extensão (padrão do Synthesia — doc 08/C14) com fallback por timer; delta-time do relógio monotônico.
5. **Candidatos de renderização** (critérios para o Maintainer eliminar e escolher): wgpu (portável, complexo), SDL2 2D (simples, batching limitado), egui (UI rápida, cena custom), WebView (acessibilidade/texto, risco de latência). *(Crítica do DA: lista sem eliminação = procrastinação — ver 06.)*
6. **DPR/acessibilidade**: coordenadas lógicas → pixels; `SetProcessDPIAware` do Synthesia (doc 03) confirma DPI obrigatório; alto contraste, labels configuráveis.

## Sincronização visual ↔ musical (REVISADO após crítica — T2)
- **Fonte de verdade = relógio monotônico (QPC-style)**; a posição do stream de áudio **corrige suavemente, não comanda**. Formulação do Graphics é a única compatível com a evidência do RECON 009: C15 prova o relógio QPC compartilhado; a ligação UI↔posição-do-BASS é lacuna 3 do doc 07 (NÃO observada). A afirmação do Perf Eng "áudio é a fonte da verdade" não tem evidência no binário e foi rebaixada a hipótese.
- Frame: `t_music = clock.now()` → culling → posições; thread de áudio nunca bloqueia render (SRW/atomics, doc 05).
- **Melody practice**: clock pausável (congela t_music esperando a nota certa — site oficial).

## Lições do Synthesia (evidência pública)
- Labels por frame eram gargalo (10.9: "major label performance improvement") → cache de texto rasterizado, invalidação por conteúdo.
- Song list era 100x lenta (10.8) → catálogo/I-O fora do caminho por frame, carga lazy/assíncrona.

## Riscos
- Duas stacks de render (GL-like + texto) duplicam código; wgpu puro exige atlas de texto próprio.
- VSync indisponível em alguns drivers → caminho por timer obrigatório (o Synthesia o codifica).
- Áudio comandando sem correção suave → notas "pulsam" (jitter).

## Perguntas ao Maintainer
1. Plataformas v1: só Windows ou cross-platform (decide wgpu vs SDL2)?
2. Labels/partitura no MVP ou fase 2?
3. Renderer próprio (wgpu) ou glue (egui/SDL2) — estamina de complexidade?
