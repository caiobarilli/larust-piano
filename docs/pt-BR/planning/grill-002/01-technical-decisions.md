> **Idioma:** [Français](../../../fr/planning/grill-002/01-technical-decisions.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-002/01-technical-decisions.md) · [繁體中文](../../../zh-TW/planning/grill-002/01-technical-decisions.md)

# GRILL 002 — Decisões técnicas D1–D14 (recomendações com justificativa)

Fontes: verificação oficial 04/12/2026 (crates.io/GitHub/sites oficiais — 03-dependency-matrix.md), RECONs 001–009, críticas da GRILL 001/002. Nada aprovado unilateralmente: aprovação em 09-maintainer-approval.md.

## D1 — Comercialidade: portfólio não-comercial (premissa)
- Consequência legal: BASS/BASSMIDI (un4seen) é **grátis para não-comercial** (confirmado no site oficial); porém depende de formulario/licença do fornecedor e é binário fechado.
- **Veto ESTRATÉGICO recomendado** (não legal): binário fechado trava o futuro comercial; repicar o motor do Synthesia contradiz a premissa "implementação própria e independente".
- Alternativa descartada: usar BASS por ser grátis — motivo: dependência de binário fechado + futuro comercial travado (custo de migração cedo).
- XXX: se o Maintainer tem intenção real de comercializar no horizonte do projeto, registrar aqui.

## D2 — UI do jogo: janela nativa Rust (egui/eframe)
- Justificativa: "PHP nunca no hot path" só é verdade com o jogo FORA do web stack; WebView reintroduziria ponte JS+HTTP no caminho quente (T8 da GRILL 001); egui dá texto/DPI/cache de fonte nativos (D7 barato).
- Alternativa descartada: WebView/web — motivo: latência de frame + protocolo formal necessário (análise GRILL 001, crítica 8).
- Laravel permanece como plataforma web separada (catálogo, perfis, progresso).

## D3 — Motor de síntese: FluidSynth 2.4.8 via DLL, link dinâmico
- Verificado: LGPL-2.1-or-later; série estável 2.4.8 (ago/2025), 2.5.2 (dez/2025); maturidade MUITO ALTA; link dinâmico permite uso mesmo em produto fechado (obrigações: citar LGPL, permitir substituição da lib, distribuir a DLL).
- **oxisynth**: LGPL-2.1 herdada (indício de obra derivada de FluidSynth), 0.1.0, mantenedor único — maturidade insuficiente e risco legal não liquidado (T5 aberta: ninguém verificou a derivação no código). Reclassificado: EXPERIMENTO de M2 atrás de `trait SynthEngine`, condicionado à verificação do repo.
- **TinySoundFont**: MIT, mas sem reverb/chorus embutidos e DSP simplificado — falha de qualidade audível para piano. ELIMINADO.
- BASS: ver D1 (veto estratégico).
- Alternativa descartada: síntese própria — motivo: custo alto, portfólio não precisa reinventar SF2 (simplicidade).

## D4 — Backend MIDI: midir 0.11.2 (MIT), WinMM na v1
- Verificado: MIT; desde 2015, ~642k downloads/ano; features winrt/WinMIDI2; cobre WinMM/WinRT/CoreMIDI/ALSA/JACK/WebMIDI.
- Justificativa: 1 crate cobre Windows agora e os demais SOs no futuro; o Synthesia mantém 3 back-ends (C6) — nós mantemos o trait e 1 backend.
- Descartado: binding WinMM próprio (duplica o midir sem ganho); MIDI Services novos (Midi2) — NÃO há crate hoje (verificado); WinRT via feature como fase 2.

## D5 — Bancada de benchmark: dual
- Bare metal Windows + MPK real: TODA meta de latência (imersão de timers de VM degrada p99; áudio null não mede e2e).
- Docker 4/6 GB: throughput/memória/carga (catálogo, API, fila) — nunca latência musical.
- Evidência: crítica GRILL 001 item 3 + Performance GRILL 002.

## D6 — Plataformas: Windows-only v1
- Traits no domínio (MidiBackend, SynthEngine, Clock, cena) garantem o reuso; **midir-Android NÃO VERIFICADO** — verificação de 1 tarde exigida antes de qualquer decisão citando mobile.
- Descartado: cross-platform v1 — custo sem público (portfólio), mobile é "futuro possível" (premissa fantasma até verificar X4).

## D7 — Labels na v1; partitura fase 2
- egui dá labels de graça (cache de fonte — lição 10.9 do Synthesia); partitura exige parser MusicXML (épica inteira; o próprio Synthesia 10.8 admite não usar a info extra).

## D8 — Teclado iluminado: fase 2
- v1: highlight de teclas na tela; midiOut para hardware só no M5+ (a MPK testável sem isso).

## D9 — Soundfont: 1 SF2 embutido + override por config
- FluidR3_GM citado como candidato — **licença do SF2 NÃO VERIFICADA**: pendência obrigatória antes de embutir.
- Soundfonts do usuário: fase 2 (UI de gerência = escopo).

## D10 — Latência: orçamento e2e por partes (hipóteses de bancada)
- MIDI-in→evento ≤1 ms | agenda→síntese ≤1 ms | buffer ≤8 ms ⇒ nominal ≤10 ms, p99 ≤16 ms (1 frame), teto 20 ms.
- Frame é thread paralela (não compete com o e2e).
- **São hipóteses a calibrar em M0** — calibrar primeiro a latência própria da MPK (senão o controlador paga a conta do app). Recomendação do DA 2 adotada: renomeadas de "metas" para "hipóteses de bancada".

## D11 — Métricas v1: ritmo, melodia, total de músicas
- Schema do C16 (Synthesia: statRhythm/statMelody/statTotalSongs/statFirstSong/statNotesHeld/statTotalNotes/statRecital) informa o modelo; v1 guarda 3 e deixa o schema pronto.

## D12 — PoC de pipe: CANCELADO
- D2=nativa elimina o 2º processo do hot path. Contrato Laravel↔Rust = 2 endpoints HTTP JSON versionados: GET catálogo/perfis; POST fatos de sessão (idempotente, dedup por session_id, no fim da prática). Offline sem catálogo = modo prática com SF2 embutido (decisão documentada).

## D13 — timeBeginPeriod: A/B pareado antes de descartar
- Evidência C9: o Synthesia usa. Protocolo: 60 s ON vs OFF, mesma máquina/carga; métricas: jitter de wakeup, jitter do callback MIDI, e2e p99; descartar só se delta <10% da variância.

## D14 — Hardware mínimo: XXX
- Informação pessoal do Maintainer (notebook atual). Impacta apenas calibração, não arquitetura.
