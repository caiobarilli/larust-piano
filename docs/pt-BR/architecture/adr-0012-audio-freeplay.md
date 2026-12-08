> **Idioma:** [Français](../../fr/architecture/adr-0012-audio-freeplay.md) · **Português (BR)** · [English (US)](../../en-US/architecture/adr-0012-audio-freeplay.md) · [繁體中文](../../zh-TW/architecture/adr-0012-audio-freeplay.md)

# ADR 0012 — Robustez do Motor de Áudio em Tempo Real e Experiência Freeplay (GRILL 005)

- **Referência canônica:** [`.ai/adr/0012-robustesse-moteur-audio-et-freeplay-grill-005.md`](../../../.ai/adr/0012-robustesse-moteur-audio-et-freeplay-grill-005.md)
- **Status:** Aprovado (GRILL 005 — Decisões 1 a 6, execução incremental sob autorização individual)
- **Data:** 2026-12-08
- **Decisor:** Maintainer
- **Auditoria:** AGY (Gemini 4 Neon Medium); duas rodadas adversariais com **Fourier — L'Ingénieur du Son** e **Pascal — L'Architecte du Système** (`gemini-4-hydrogen-medium`)
- **ADRs anteriores preservados:** [ADR 0003](../../../.ai/adr/0003-motor-musical-m0-r01.md), [ADR 0005](../../../.ai/adr/0005-midi-fisico-e-calibracao-m0-r02.md), [ADR 0006](../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md), [ADR 0007](../../../.ai/adr/0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md), [ADR 0008](../../../.ai/adr/0008-synth-engine-e-ring-spsc-m2-r05.md), [ADR 0011](../../../.ai/adr/0011-arquitetura-sintese-rustysynth-e-soundfonts-sf2.md).

---

## 1. Contexto e constatações no Windows nativo

A primeira validação prática no **Windows nativo** com o **AKAI MPK Mini** e o SoundFont **MuseScore General** (SHA-256 verificado) confirmou a produção de som, revelando seis problemas: (1) latência perceptível, (2) volume percebido muito baixo, (3) sensibilidade (*velocity*) insatisfatória, (4) Freeplay não abre sem dispositivo MIDI conectado, (5) teclas virtuais não produzem som ao clique do mouse, (6) feedback visual insuficiente da intensidade das notas.

A bancada de desenvolvimento utiliza o **AKAI MPK Mini**; o **Casio de 88 teclas** fica reservado para a validação final; o **Windows nativo** permanece como referência para medições físicas de latência.

---

## 2. Fatos comprovados, Hipóteses e Contribuições do GRILL 005

### 2.1 Fatos comprovados no código e nas dependências fixadas

- **Caminho MIDI e WASAPI:**
  - `rp_freeplay.rs:117-131` executa polling com `thread::sleep(500 µs)` após um `mpsc::sync_channel` (`midir_backend.rs:84-94`, `inbound.rs:115`).
  - `cpal 0.17.3` (`wasapi/device.rs:705-712, 1230-1235`, auditoria **Fourier** Rodada 1, confirmada por **Pascal** Rodada 2) inicializa o WASAPI em modo compartilhado v1 (`IAudioClient::Initialize`, `hnsPeriodicity = 0`), sujeito ao piso `DefaultDevicePeriod` (~10 ms). `BufferSize::Fixed` não reduz sozinho esse piso.
  - `cpal 0.17.3` (`Cargo.toml:145-147, 214-216`, auditoria **Pascal** Rodada 2): `audio_thread_priority` introduz dependência historicamente `MPL-2.0`, fora da whitelist de `engine/deny.toml`.
- **Atenuação relativa interna do `rustysynth 1.3.8` (auditoria Fourier Rodada 1):**
  - `master_volume = 0.5` (`-6,02 dB`), `channel_gain = (volume * expression)^2` (`-4,42 dB`), pan central `cos(π/4)` (`-3,01 dB`): **`-13,45 dB` de atenuação relativa fixa** antes de velocity e SoundFont, mais **`-11,91 dB`** de atenuação relativa em `velocity = 64` via `(v/127)^2` (`voice.rs:141`). *Trata-se de atenuações relativas em dB, e não de níveis absolutos medidos em dBFS.*
  - `NON_AUDIBLE = 1.0e-3` (`-60 dB`, `soundfont_math.rs:11`, `voice.rs:194`) corta imediatamente toques muito suaves (`v <= 4..8`).
  - Cruzamento **Fourier / Pascal** (Rodada 2): `BiQuadFilter` para de ser processado ao fim do envelope (`voice.rs:202`); o risco de denormals persistentes em silêncio concentra-se no `AllPassFilter` do `Reverb` (`reverb.rs:328-391`).
- **Bugs e desvios arquiteturais comprovados (dossiê + auditoria Pascal Rodada 1):**
  - Encerramento imediato sem MIDI (`rp_freeplay.rs:283-286`); ausência de hit-testing de mouse (`rp_freeplay.rs:465-537`); `ActiveNotes([bool; 128])` no lugar de `PianoState` (`keyboard.rs:212-236`, `rp_freeplay.rs:486, 525`).
  - Perda do `SpscConsumer` real no fallback (`rp_freeplay.rs:220-243`); `SPSC_CAPACITY = 512` em vez de `2048` (`rp_freeplay.rs:24`); `switch_midi_port` bloqueando via `join()` na UI sem `note_off_all` (`rp_freeplay.rs:388-407`); `EngineSwapSlots` chamando `try_lock` em todo callback e `mpsc::try_send` em RT (`output.rs:206-266, 375-377`); truncamento multicanal `frames > 4096` (`output.rs:388-403`); repaint incondicional a ~120 Hz (`rp_freeplay.rs:540`).

### 2.2 Hipóteses pendentes de medição empírica

1. Decomposição real da latência e2e no Windows nativo (`midir -> SPSC -> WASAPI -> DAC`) e atendimento de `<= 10 ms` nominal / `p99 <= 20 ms` após remoção de `sleep(500 µs)`.
2. Níveis absolutos medidos (Peak dBFS, dBTP, RMS, LUFS) de `MuseScore_General.sf2` e `FluidR3_GM.sf2`.
3. Histograma real de velocities do AKAI MPK Mini (`N >= 100`) e, na validação final, do Casio 88 teclas.
4. Razão `CPU_silencio / CPU_ativo` em 10 s de silêncio pós-nota com reverb ativo.

### 2.3 Conhecimentos absorvidos de `georgi/dsp-for-vibecoders`

Aplicação seletiva das regras de [`georgi/dsp-for-vibecoders`](https://github.com/georgi/dsp-for-vibecoders): contratos e unidades (`dB` vs `dBFS` vs `dBTP` vs `LUFS`, Cap. 1); disciplina RT estrita, SPSC para teclado virtual e metering `AtomicU32` (Cap. 2); gain staging limpo sem waveshaper ingênuo com aliasing (Caps. 3, 4, 7); suavização `alpha = exp(-1/(tau*fs))` (Cap. 5); suíte *anti-Goodhart* e *tail latency* `p50/p99/p99.9/max` (Caps. 11, 12); sub-blocking de buffers superdimensionados (Cap. 13); audição controlada com loudness matching (Cap. 14); separação Zona 1 / Zona 2 (Cap. 15).

---

## 3. Decisões aprovadas

1. **Sequência incremental (aprovação individual exigida antes de cada incremento):**
   - **Incremento 1:** Exclusivamente instrumentação e diagnóstico baseline (zero correções funcionais P0).
   - **Incremento 2:** Independência do Freeplay, interação por mouse, caminho MIDI direto (`midir` -> `SpscProducer`), segundo ring SPSC + máscara `[u8; 128]` anti-colisão no mesmo canal, feedback visual baseado em `PianoState`, repaint orientado a eventos e correção dos bugs identificados.
   - **Incremento 3:** Gain staging (`MasterGain` suavizado + metering), curvas de velocity (`VelocityCurve`) e qualidade sonora.
   - **Incremento 4:** Validação física no Windows nativo (AKAI MPK Mini e depois Casio 88 teclas) e avaliação dos critérios do `ADR 0011`.
2. **`MasterGain` e limiter:** `MasterGain` ajustável e suavizado com medição de pico e clipping (`AtomicU32`). Limiter somente mediante evidências empíricas; nenhum lookahead sem justificativa empírica e aprovação expressa.
3. **`VelocityCurve`:** `Neutral` como padrão (identidade verdadeira MIDI `0..=127`); perfis configuráveis incluindo `Mini-Keys`; qualquer piso mínimo (contra `NON_AUDIBLE`) deve ser explícito e separado de `Neutral`.
4. **Velocity do mouse:** determinada pela posição vertical Y dentro da tecla (topo suave, base forte), com `NoteOff` garantido (glissando, saída de janela, perda de foco).
5. **Restrições mantidas:** `ADR 0011` e `ADR 0006 DEC-09` intactos sobre WASAPI, `IAudioClient3`, `timeBeginPeriod`, `audio_thread_priority`, `rustysynth`, `cpal`, `unsafe_code = "forbid"` e `engine/deny.toml`. M3/R07 não iniciado.
6. **Ressalvas técnicas obrigatórias:**
   - Um `AtomicBool` *fast-path* em `EngineSwapSlots` não elimina completamente o mutex do caminho de áudio: não declarar esse caminho *lock-free* enquanto existir `try_lock` no callback.
   - Distinguir rigorosamente atenuação relativa (`dB`) de nível absoluto (`dBFS`); nunca apresentar estimativas como medições realizadas.
   - Manter separados fatos comprovados, hipóteses e decisões.
