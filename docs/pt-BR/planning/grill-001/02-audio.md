> **Idioma:** [Français](../../../fr/planning/grill-001/02-audio.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-001/02-audio.md) · [繁體中文](../../../zh-TW/planning/grill-001/02-audio.md)

# GRILL 001 — Audio Engineer (propostas)

Status: proposta (não decisão). Evidências: docs 02, 04, 05, 08, 00.

## Propostas
1. **Motor musical em 3 módulos desacoplados**: (a) fila de eventos MIDI com timestamp; (b) sintetizador orientado a soundfont SF2/SF3; (c) backend de saída com callback de buffer. Espelha o modelo evidenciado do Synthesia (`BASS_MIDI_StreamCreate` + `StreamEvents`/`StreamEvent` — síntese por evento, não por arquivo).
2. **Critérios de seleção antes de bibliotecas** (decisão = Maintainer): licença (comercial? GPL?), latência de callback estável, portabilidade Win/Mac/Linux, maturidade em Rust, custo de manutenção.
   - Candidatos por característica (sem decisão): **oxisynth** (fork Rust de FluidSynth), **FluidSynth via FFI** (LGPL), **TinySoundFont** (C, MIT, via FFI), síntese própria; saída: **CPAL** (WASAPI/CoreAudio/ALSA/ASIO) ou WASAPI direto.
   - **BASS+BASSMIDI via FFI** = réplica do Synthesia, mas licença comercial-paga (doc 00) — provável veto se comercial.
3. **Built-in synth com degradação graciosa** (aprendizado C13): init versionado → falha ⇒ app continua sem áudio interno (MIDI externo segue), mensagem equivalente; version gate explícito (o Synthesia rejeita BASSMIDI ≤2.4.14); fallback em cascata com mensagens por etapa (lib não carrega / símbolo ausente / versão errada).
4. **Clock**: relógio monotônico único (Rust `Instant` = QPC no Windows) compartilhado; eventos injetados por posição no stream; `timeBeginPeriod` possivelmente dispensável se o agendamento vive na thread de callback do áudio (hipótese).
5. **Metas numéricas de partida** (propostas, a calibrar): nota→som ≤10 ms (buffer de saída ~5–10 ms); jitter de callback <1 ms; polifonia ≥128 vozes (hipótese); render/UI em thread separada do áudio (padrão Synthesia doc 05).

## Evidências
- Síntese por evento + SF2/SF3 + `FontInitUser` (soundfont customizável): doc 02.
- Degradação + version gate: doc 08/C13 (strings do MidiComm_bass).
- QPC compartilhado / timeBeginPeriod / prioridade de thread: docs 04–05 (capacidade confirmada; semântica não observada).

## Riscos
- BASS é a única síntese "evidência completa"; candidatos Rust terão comportamento distinto (hipótese).
- Latência ≤10 ms pode exigir backend exclusivo (WASAPI) — conflito com outros apps.
- Qualidade de síntese do TinySoundFont possivelmente inferior a FluidSynth/BASSMIDI (hipótese).

## Perguntas ao Maintainer
1. O produto será comercial? (descarta/permite BASS e condiciona todas as licenças)
2. Soundfonts do usuário são requisito ou o app embute um soundfont próprio?
3. Latência alvo: 10 ms ou abaixo (exige backend exclusivo no Windows)?
