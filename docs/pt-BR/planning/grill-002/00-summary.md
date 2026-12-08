> **Idioma:** [Français](../../../fr/planning/grill-002/00-summary.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-002/00-summary.md) · [繁體中文](../../../zh-TW/planning/grill-002/00-summary.md)

# GRILL 002 — Sumário consolidado

Data: 2026-12-04 | Coordenador: OpenCode — GLM-5.3 Flash | Subagentes: 100% `opencode-go/glm-5.3-flash` (garantia verificada; sem fallback).

## Participantes
Dependency Matrix Engineer (verificação oficial crates.io/GitHub/sites), Software Architect + Graphics Engineer (unificados), Performance Engineer (rodada 1) e Devil's Advocate (rodada 2, crítica final). Base: docs/research/synthesia/ (RECONs 001–009) + docs/planning/grill-001/ (propostas NÃO tratadas como aprovadas).

## Premissas do Maintainer (vínculo)
Laravel+Rust centrais; **PHP não integra a aplicação** (Laravel = plataforma web separada por processo; PHP só em benchmarks comparativos); Synthesia = referência técnica; implementação própria e independente; portfólio profissional (não-comercial agora); Terraform + pipelines independentes (app × infra); mobile futuro possível; AKAI MPK Mini Mk II real; simplicidade.

## Recomendações consolidadas D1–D14 (NENHUMA aprovada — ver 09-maintainer-approval.md)

| D# | Decisão | Recomendação única | Status |
|---|---|---|---|
| D1 | Comercial? | Portfólio não-comercial (premissa). BASS legalmente grátis para não-comercial (confirmado no site), porém veto ESTRATÉGICO recomendado (binário fechado, trava comercial futuro, replica o motor do Synthesia) | Recomendação; estratégia = XXX Maintainer |
| D2 | UI do jogo | **Janela nativa Rust** (egui/eframe); Laravel fora do hot loop; web para catálogo/perfis/progresso | Recomendado |
| D3 | Motor de síntese | **FluidSynth 2.4.8 via DLL + link dinâmico** (LGPL-2.1 confirmado, maduro, qualidade alta). oxisynth = experimento de M2 atrás de trait, APENAS após verificação da T5 (obra derivada) no repo. TinySoundFont ELIMINADO (sem reverb/chorus = falha audível). BASS = veto estratégico (ver D1) | Recomendado (divergência central resolvida pelo DA 2) |
| D4 | Backend MIDI | **midir 0.11.2 (MIT), backend WinMM na v1**; WinRT via feature depois; MIDI Services novos (Midi2) SEM crate hoje — não usar | Recomendado |
| D5 | Bancada | Latência: bare metal Windows + MPK real (participação humana). Docker 4/6 GB: só throughput/memória | Recomendado |
| D6 | Plataformas | Windows-only v1; portabilidade só via traits (MidiBackend, SynthEngine, Clock, cena); verificação midir-Android ANTES de qualquer decisão citando mobile | Recomendado |
| D7 | Labels/partitura | Labels de nota na v1 (texto é nato no egui); partitura = fase 2 | Recomendado |
| D8 | Teclado iluminado | Fase 2 (midiOut p/ hardware); v1 = highlight de teclas na tela | Recomendado |
| D9 | Soundfont | 1 SF2 embutido + override por config. **Verificar a licença do SF2 escolhido antes de embutir** (FluidR3_GM: licença a confirmar — NÃO VERIFICADO nesta rodada) | Recomendado com pendência |
| D10 | Latência | Orçamento e2e por partes: MIDI-in→evento ≤1 ms; agenda→síntese ≤1 ms; buffer ≤8 ms ⇒ nominal ≤10 ms, p99 ≤16 ms, teto 20 ms. **São hipóteses de bancada (M0)**, não metas; calibrar a latência própria da MPK primeiro | Hipóteses a calibrar |
| D11 | Métricas v1 | 3: ritmo, melodia, total de músicas (schema C16 informa; estatísticas finas fase 2) | Recomendado |
| D12 | PoC de pipe | **CANCELADO** (D2=nativa elimina o 2º processo do hot path). Contrato Laravel↔Rust reduzido a 2 endpoints HTTP JSON versionados: (1) busca catálogo/perfis, (2) upload de fatos de sessão no fim da prática (idempotente, dedup por session_id) | Resolvido |
| D13 | timeBeginPeriod | A/B pareado (60 s ON vs OFF, mesma máquina/carga); descartar só se delta <10% da variância (evidência C9: Synthesia usa) | Protocolo aprovável |
| D14 | Hardware mínimo | **XXX** (informação pessoal do Maintainer; só afeta calibração, não arquitetura) | XXX |

## Arquitetura proposta (resumo — detalhes em 02)
Workspace Rust: `rp-core` (MidiEvent + estado de notas/pedal + evaluator + trait Clock), `rp-midi` (trait MidiBackend + midir + loopback), `rp-synth` (trait SynthEngine + FluidSynth-DLL + headless/null), `rp-render` (cena descrita como dados → offscreen-testável; egui só pinta), `rp-app` (janela). Laravel: catálogo, perfis, progresso (verdade autoritativa SQL). Offline: fila local APPEND-ONLY de fatos brutos + sync quando online (SEM cache de leitura, SEM segunda fonte de verdade — corte do DA 2).

## Divergências da rodada (resolvidas em consenso)
- **X1 (central)**: oxisynth vs TinySoundFont vs FluidSynth — resolvida: FluidSynth-DLL, com oxisynth condicionado à T5 e TinySoundFont eliminado.
- X7: descarte do BASS com preços não verificados — reclassificado: legalmente OK para v1 não-comercial, veto estratégico (não legal). Decisão final: XXX.
- X5/X6: local-first cortado pela crítica.

## Roadmap (resumo — detalhes em 08)
M0 (MPK + Clock no bare metal, calibração) → M1 (teclado na tela) → M2 (FluidSynth+SF2 soa) → M3 (notas caindo; **critério de eliminação do render escrito antes**) → M4 (melodia + evaluator) → M5 (Laravel: catálogo + fatos + progresso).

## Consumo global
Chamadas MCP REA: 0. Subagentes: 4 (todos GLM-5.3 Flash). Webfetch/websearch oficiais: feitas pelos subagentes (matriz de dependências). Tempo: ~45 min de 60. Tokens: não mensuráveis internamente.

Documentos: 00-summary.md, 01-technical-decisions.md, 02-proposed-architecture.md, 03-dependency-matrix.md, 04-risk-register.md, 05-testing-strategy.md, 06-benchmark-strategy.md, 07-infrastructure.md, 08-development-roadmap.md, 09-maintainer-approval.md.
Os subagentes investigam e debatem. O coordenador consolida. O Maintainer aprova. PARE.
— OpenCode — GLM-5.3 Flash
