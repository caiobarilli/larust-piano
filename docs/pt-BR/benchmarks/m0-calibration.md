> **Idioma:** [Français](../../fr/benchmarks/m0-calibration.md) · **Português (BR)** · [English (US)](../../en-US/benchmarks/m0-calibration.md)

# Bancada de Calibração M0/R02 — Entrada MIDI Física e Relógio

Status: **Pronto para execução física em bare metal (medições da AKAI MPK Mini Mk II aguardando intervenção do Maintainer).**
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

- **Enumeração MPK (`--list`):** *AGUARDANDO EXECUÇÃO FÍSICA*
- **Jitter timer 60 s (`--bench-timer`):** *AGUARDANDO EXECUÇÃO FÍSICA*
- **Captura física MPK ≥ 200 eventos (`--capture`):** *AGUARDANDO EXECUÇÃO FÍSICA*
