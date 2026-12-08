> **Idioma:** [Français](../../fr/benchmarks/m0-calibration.md) · **Português (BR)** · [English (US)](../../en-US/benchmarks/m0-calibration.md) · [繁體中文](../../zh-TW/benchmarks/m0-calibration.md)

# Bancada de Calibração M0/R02 — Entrada MIDI Física e Relógio

Status: **Medições bare metal executadas em 07/12/2026 (AKAI MPK Mini Mk II conectada ao host Windows; resultados na seção 5).**
Decisão de referência: [`ADR 0005`](../../../.ai/adr/0005-midi-fisico-e-calibracao-m0-r02.md).

---

## 1. Especificações de hardware verificadas empiricamente (D14)

Coletadas diretamente no host (somente leitura, nenhum valor estimado):

| Campo | Valor verificado (`[OBS]`) |
| --- | --- |
| Modelo | `Dell Inc. Vostro 3520` |
| Processador | `12th Gen Intel(R) Core(TM) i7-1255U` (10 cores / 12 threads) |
| Memória RAM | `16.849.293.312` bytes (`15.69 GiB` utilizáveis / `16 GB` físicos) |
| Sistema host (bare metal) | `Microsoft Windows 11 Pro 10.0.26300 (Build 26300)` |
| Áudio integrado | `Cirrus Logic High Definition Audio` · `Intel Smart Sound (USB / Bluetooth)` |
| Controladora MIDI | `AKAI MPK Mini Mk II` (`USB\VID_09E8&PID_0045&MI_01`, driver Microsoft USB MIDI class-compliant) |

---

## 2. Distinção rigorosa de métricas (Verdade FIRST)

1. **Jitter de wakeup do timer (`--bench-timer`):** excedente (*overshoot*) medido em relação ao sleep alvo (ex.: 1.000 µs) sobre `MonotonicClock`. Mede a granularidade do agendador do SO, **e não** a latência MIDI.
2. **Intervalos entre eventos (`--capture`):** espaçamento temporal entre eventos MIDI consecutivos recebidos. Reflete a execução humana/controladora, **e não** a latência física USB→aplicação.
3. **Contadores da fila de software (`received_events`, `dropped_events`, `ignored_messages`):** `dropped_events == 0` confirma ausência de descarte na fila bounded em memória, **sem provar** ausência de perdas no driver do SO ou no hardware USB.
4. **Latência física ponta a ponta (MIDI→som, D10):** será medida em **M2/R06** após integração do motor de síntese de áudio.

---

## 3. Status de D13 (`timeBeginPeriod` no Windows)

O workspace `engine/` impõe `unsafe_code = "forbid"`. Não há crate pública segura, mantida e com licença permissiva que encapsule `timeBeginPeriod`/`timeEndPeriod` sem FFI `unsafe` própria. Conforme diretriz do Maintainer, **o toggle ON/OFF de `timeBeginPeriod` permanece registrado como pendência fundamentada** (`ADR 0005`). O comando `--bench-timer` mede primeiro o jitter baseline nativo do Windows 11 Build 26300 para avaliar empiricamente se alguma exceção FFI isolada será sequer necessária.

---

## 4. Procedimento reproduzível em bare metal Windows

1. Baixar o artefato `rp-midi-probe-windows-x86_64` (`rp-midi-probe.exe`) gerado pelo job `Engine Physical MIDI (windows-latest)` do PR, ou compilar nativamente no Windows:
   ```powershell
   cd engine
   cargo build --release --bin rp-midi-probe --features physical-midi --locked
   ```
2. Conectar a **AKAI MPK Mini Mk II** via USB no host Windows bare metal.
3. Executar os três comandos e colar as saídas exatas na seção 5 abaixo:
   ```powershell
   .\rp-midi-probe.exe --list
   .\rp-midi-probe.exe --bench-timer --seconds 60 --sleep-us 1000
   .\rp-midi-probe.exe --capture "MPK Mini Mk II" --count 200
   ```

---

## 5. Resultados medidos em bare metal

Execução em 07/12/2026, host Windows nativo (o WSL serviu apenas para disparar o processo
Windows — nenhum WSL/Docker no caminho de medição), binário do artefato de CI
`rp-midi-probe-windows-x86_64` (run 47859666742, job `Engine Physical MIDI (windows-latest)`
= SUCCESS, commit `8cff0ee`):
SHA-256 `dd820b914804f96a96798a990b5133e802c95d01875f5e9e3daa7c610d56c29a`.

### 5.1 Enumeração MPK (`--list`)

| ID | Port Name |
| --- | --- |
| 0 | MPK Mini Mk II |

### 5.2 Jitter do timer, 60 s (`--bench-timer --seconds 60 --sleep-us 1000`)

| Metric | Value |
| --- | --- |
| OS | `windows` (x86_64) |
| Duration (s) | 60 |
| Target sleep (us) | 1000 |
| Samples | 30483 |
| Mean overshoot (us) | 967.91 |
| Stddev (us) | 543.59 |
| Variance (us^2) | 295487.80 |
| Overshoot p50 / p95 / p99 / max (us) | 997 / 2094 / 2487 / 18449 |

Nota (D13): o toggle ON/OFF de `timeBeginPeriod` no Windows permanece como pendência
fundamentada (workspace impõe `unsafe_code = "forbid"`). Baseline sem o toggle: excedente
do relógio monotônico p99 = 2487 µs (2,5 ms), máx 18,4 ms — insumo documentado para as
decisões de agendamento em M1/M3; uma eventual exceção FFI exigiria re-benchmark próprio.

### 5.3 Captura física da MPK (`--capture 0 --count 200`), Maintainer tocando

| Metric | Value |
| --- | --- |
| Port | `0` (MPK Mini Mk II) |
| Captured events | 200 |
| Total span (ms) | 12277.34 |
| Queue received_events | 200 |
| Queue dropped_events | 0 |
| Ignored messages | 0 |
| Inter-event delta min / p50 / p95 / p99 / max (us) | 922 / 32758 / 202011 / 277240 / 414964 |

Conforme a nota do próprio probe: os intervalos inter-evento medem o espaçamento
humano/controlador, **não** a latência física USB→aplicação; `dropped_events == 0` confirma
zero descartes na fila de software, sem provar ausência de perdas no driver ou no hardware.

### 5.4 Janela de monitoramento (45 s, `--monitor 0`), Maintainer tocando

| Metric | Value |
| --- | --- |
| Events observed | 112 |
| NoteOn / NoteOff | 56 / 56 (equilibrados) |
| Velocity min / p50 / max | 1 / 72 / 127 |
| Distinct notes | 25 |
| Queue drops / ignored | 0 / 0 |
| CC events in window | 0 (nenhum CC64/wheel capturado nesta janela) |

### 5.5 Critérios de saída M0/R02 (roadmap GRILL 003)

- Medições registradas em `docs/{fr,pt-BR,en-US}/benchmarks/m0-calibration.md`: **atendido**.
- Zero descartes na fila de software sob execução física: **atendido** (0 drops / 0 ignored
  nas duas sessões).
- Integridade NoteOn/NoteOff: **atendida** (56/56 equilibrados; contagens `PianoState`
  consistentes).
- Baseline do timer (D13) medido: **atendido** (§5.2); o toggle `timeBeginPeriod` segue
  como pendência fundamentada, aguardando abstração segura.
- Latência física ponta a ponta: **explicitamente fora do escopo** de M0/R02 (D10 — medida
  em M2/R06 com o motor de síntese); nenhuma alegação de e2e é feita aqui.

### 5.6 Limitações da metodologia

1. Uma rodada de timer de 60 s e duas sessões físicas (captura de 200 eventos + monitor de
   45 s); não é uma campanha estatística exaustiva ao longo de dias/perfis de temperatura.
2. A janela de monitoramento não incluiu movimento de CC/sustain; o tratamento de CC64 segue
   validado apenas por testes de unidade nesta rodada.
3. Os timestamps vêm do `MonotonicClock` do processo, com polling de 500 µs
   (`POLL_INTERVAL`); latência do lado USB/driver não é observável com esta ferramenta.
