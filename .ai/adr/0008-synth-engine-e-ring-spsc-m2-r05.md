# ADR 0008 — Contrato `SynthEngine` e Ring Buffer SPSC MIDI→Áudio (M2/R05)

- **Status:** Proposto (aguardando aprovação do Maintainer)
- **Data:** 08/12/2026
- **Decisor:** Maintainer (proposta: OpenCode — GLM-5.3 Flash)
- **Referências:** [`ADR 0005`](0005-midi-fisico-e-calibracao-m0-r02.md) (D4/D5/D10/D13),
  [`ADR 0006`](0006-arquitetura-ui-sintese-e-persistencia-grill-003.md) (`DEC-02`, `DEC-03`),
  roadmap revisado GRILL 003 (M2/R05–R06).

## Contexto

Com a M1 fechada (teclado visual validado fisicamente em 08/12/2026), a M2 precisa de:
1. Um **contrato de síntese** estável para que `NullSynth` (headless, CI) e o backend real
   (`rustysynth`, sob auditoria `DEC-02` pendente) sejam intercambiáveis sem tocar o resto
   do motor;
2. Um **canal MIDI→áudio** entre a thread de entrada (probe/`MidirBackend`) e a thread de
   áudio (`cpal`), com descartes contabilizados — sem locks na thread de áudio (D10:
   latência e2e será medida em R06; a fila é o primeiro elo da medição).

Restrições herdadas: `unsafe_code = "forbid"` (workspace), headless 100 % testável,
`dropped_events == 0` significa apenas fila de software (pitfall #11 do probe), CI 3 SOs.

## Decisão (proposta)

### D-R05.1 — Crate `rp-synth` (novo membro do workspace `engine/`)

- `rp-synth` contém: o trait `SynthEngine`, o `NullSynth` e (em R06, atrás do feature
  `rustysynth`) o backend real. O trait fica em `rp-synth`, **não** em `rp-core`:
  síntese é áudio, não domínio musical headless.
- Dependências do trait: apenas `rp-core` (tipos `Channel`, `Note`, `Velocity`,
  `ControlValue`).

### D-R05.2 — Contrato `SynthEngine`

```rust
/// Motor de síntese audio-rate (M2). Contrato de tempo real:
/// - a instância é possuída EXCLUSIVAMENTE pela thread de áudio (`Send`, não `Sync`);
/// - `render` não aloca, não adquire lock, não faz syscall e é O(frames);
/// - eventos MIDI entram APENAS pelos métodos abaixo, a partir da thread de áudio
///   (a entrega thread→thread é responsabilidade do ring buffer SPSC, D-R05.3).
pub trait SynthEngine: Send {
    fn sample_rate(&self) -> u32;

    fn note_on(&mut self, channel: Channel, note: Note, velocity: Velocity);
    fn note_off(&mut self, channel: Channel, note: Note);
    fn control_change(&mut self, channel: Channel, controller: u8, value: ControlValue);

    /// Renderiza exatamente `frames` frames estéreo intercalados em `out`
    /// (`out.len() == frames * 2`; L/R intercalado — formato do `cpal` típico).
    /// Deve consumir os eventos já entregues e produzir amostras; silêncio
    /// (zeros) quando não há notas soando.
    fn render(&mut self, out: &mut [f32], frames: usize);

    /// Recomeça o estado (todas as vozes silenciadas, controladores zerados).
    fn reset(&mut self);
}
```

- **`Send`, não `Sync`:** a instância vive só na thread de áudio; o input fala com ela
  através do ring (D-R05.3), nunca por `&mut` compartilhado.
- **Formato de saída:** intercalado L/R (`frames * 2`), alinhado ao fluxo do `cpal`
  validado em R06; conversões pertencem ao adaptador de áudio, não ao trait.
- **Eventos dentro de `render`?** Não: os métodos `note_*`/`control_change` são chamados
  pela thread de áudio drenando o ring ANTES de `render` no mesmo callback — mantém o
  trait simples e o custo por callback previsível.

### D-R05.3 — Canal MIDI→áudio: ring SPSC **wait-free** em átomo puro (`rp-midi::spsc`)

**Correção honesta (Verdade FIRST):** a versão anterior deste ADR propunha
`UnsafeCell<MaybeUninit>` para armazenar os eventos in-place. Isso **não é implementável**
com `unsafe_code = "forbid"`: `UnsafeCell::get()` devolve `*mut T` e qualquer
desreferenciação exige bloco `unsafe`. O design foi revisto — nenhuma memória in-place
compartilhada; a fila inteira vive em **átomos** e o workspace permanece 100 % seguro.

- Payload especializado: `MidiEvent` é `Copy` e cabe em **128 bits**
  (`timestamp_us: u64` + bytes da mensagem empacotados; `MidiMessage::from_bytes`
  já existe em `rp-core`). O ring transporta **pares de `AtomicU64`** — nenhuma
  desreferenciação de ponteiro é necessária.
- Estrutura (`rp-midi::spsc`, módulo novo):
  - `capacity` potência de 2 (padrão 2048, igual ao `DEFAULT_CAPACITY` do
    `MidirBackend`), indexação por máscara;
  - por slot: `lo: AtomicU64`, `hi: AtomicU64` (payload) e `turn: AtomicU64`
    (protocolo de turnos par/ímpar estilo Lamport — SPSC sem ABA, single producer,
    single consumer);
  - produtor (thread de coleta): `Acquire` no `turn` → escreve `lo`/`hi` →
    `Release` no `turn` (publica);
  - consumidor (thread de áudio): `Acquire` no `turn` → lê `lo`/`hi` →
    `Release` no `turn` (libera o slot);
  - contadores `pushed/popped/dropped: AtomicU64` e contador de perda
    `lost: AtomicU64` (`Relaxed` para estatística; ver D-R05.6 para o protocolo
    atômico de limpeza); fechamento detectável (`closed`, setado por `Drop` do
    produtor com `Release`, sem bloqueio).
- **Garantias:** cada operação é **wait-free O(1)** — sem alocação, sem locks, sem
  syscall no caminho de áudio; ordem FIFO garantida (SPSC); o par
  `Release`/`Acquire` no `turn` prova a visibilidade do payload antes da virada de
  turno (o compilador/banco de memória não pode reordenar o payload após o `Release`
  nem o payload antes do `Acquire`). Nada disso requer `unsafe` — átomo não é
  dereferência de ponteiro.
- Por que não `crossbeam-channel`: introduziria dependência nova (exige sua
  aprovação) e semântica MPMC; por que não `mpsc::sync_channel`: locks internos no
  caminho de áudio (requisito D10). A fila existente do `MidirBackend` fica intocada
  (input → thread de coleta); o ring é o elo **coleta → áudio**.

### D-R05.6 — Descartes, recuperação determinística e notas presas

Um `NoteOff` descartado deixaria a nota soando para sempre (nota presa) — na síntese
(R06) e no destaque visual da M1. Protocolo em três camadas:

**Dimensão do risco:** `capacity = 2048` (≥ 10 s de evento contínuo a 200 eventos/s);
a M0/R02 mediu **0 descartes** em jogo físico real (dossiê de calibração) — o caso é
patológico, não rotineiro.

**Sinalização (ponto 1 do Maintainer — recuperação concorrente):** o flag binário
`lost` é substituído por um **contador de perda** `lost: AtomicU64`, incrementado pelo
produtor (`fetch_add`, 1 por descarte) e **nunca** zerado pelo produtor. O consumidor
nunca sobrescreve cegamente: só limpa com `compare_exchange(current → 0)`. Assim, um
descarte ocorrido durante a recuperação **não pode ser apagado**: o CAS falha (o
contador mudou) e a recuperação recomeça. Protocolo do consumidor:

```text
loop {
    v   = lost.load(Acquire);
    if v == 0 { break; }                        // sem perda pendente
    recover();                                   // ver protocolo abaixo
    if lost.compare_exchange(v, 0, AcqRel, Acquire).is_ok() { break; }
}                                                // CAS falhou ⇒ novo descarte ⇒ novo passe
```

Progresso: cada novo passe só ocorre se o produtor sinalizou mais perdas; em ausência
de descartes contínuos o laço termina no primeiro passe. Com descartes contínuos
(sobrecarga sustentada), a recuperação se repete por callback — custo limitado e
constante (abaixo), nunca bloqueante.

**Protocolo `recover()` (ponto 2 — determinístico, na ordem exata):**
1. `drain-and-discard`: esvaziar o ring descartando TODO evento pendente — eventos
   antigos enfileirados reativariam notas após a recuperação; durante a recuperação
   o consumidor aceita apenas o estado limpo (ponto de reset musical).
2. Pedais: `control_change(CC64 = 0)` e `control_change(CC66 = 0)` — sustain e
   sostenuto **antes** das notas, pois CC123 não silencia vozes sob sustain (o
   envelope continua na fila do sintetizador).
3. Todas as 128 notas: `note_off` explícito por nota (mais determinístico que CC123).
4. `engine.reset()` — derruba qualquer voz restante independentemente de pedal
   (silêncio comprovado, não depende do comportamento de CC123 do backend).
5. `PianoState` da sessão é **recriado** (`PianoState::new()`) — nenhuma nota presa
   no destaque visual; nenhuma mudança no `rp-core` é necessária.
6. Eventos novos chegados DURANTE a recuperação: ficam no ring e são processados
   normalmente no primeiro passe após o CAS bem-sucedido (nada se perde além dos
   descartes já contabilizados).

**Encerramento do produtor (combinado com perda):**
- `closed` (setado por `Drop` do produtor, `Release`):
  - sem perda pendente: drenar **processando** todos os eventos restantes (são reais,
    não perdidos), então varredura de notas + `reset` — encerra em silêncio;
  - com perda pendente: o protocolo do contador manda — descartar o pendente,
    `recover()`, encerrar em silêncio.

**Tempo real:** a varredura custa ≤ 130 chamadas de engine + drenagem ≤ `capacity`
eventos (pior caso O(2048), uma vez por recuperação) — **limitada e constante**,
alocação zero. É o único caminho que excede O(frames), raro e documentado.

### D-R05.7 — Garantias da API do SPSC (ponto 3 do Maintainer)

**Exclusividade por construção:** `SpscRing::new(capacity) -> (SpscProducer<T>,
SpscConsumer<T>)`. Os handles não implementam `Clone`/`Copy`; não há getter/campo
público do anel; o tipo `SpscRing` fica privado ao módulo. Não existe segunda via de
`&mut`/envio — o compilador garante 1 produtor e 1 consumidor. `Producer`/`Consumer`
implementam `Send` (`T: Send`) e **não** `Sync` (cada handle pertence a uma thread).

**Prova de ordenação (cadeias happens-before, sem `unsafe`):**
- S1 (publicação): escritas do payload (`lo`, `hi`, Relaxed) → `turn.store(turn+1,
  Release)` → *synchronizes-with* → `turn.load(Acquire)` do consumidor → leituras do
  payload. Logo o payload é integralmente visível antes do consumo.
- S2 (liberação): leituras do consumidor → `turn.store(turn+1, Release)` →
  *synchronizes-with* → `turn.load(Acquire)` do produtor → sobrescritas do payload.
  Logo o produtor jamais sobrescreve um slot em leitura.
- Turnos ímpares = slot ocupado; pares = livre; comparação por valor absoluto do
  contador (u64) — sem ABA (1P/1C).
- Afirmação delimitada: **produtor wait-free O(1)** (uma tentativa: empurra ou
  descarta; nunca gira/espera); **consumidor wait-free O(min(disponível, capacity))**
  — passos limitados por constante, independentes do progresso/agendamento da outra
  thread; nenhuma operação bloqueia ou gira. "Lock-free" segue como consequência do
  wait-free (progresso do sistema garantido).

**Critérios de teste (todos headless, `#[cfg(test)]` + integração):**
1. Concorrência real: 2 threads, 1.000.000 eventos com sequência embutida no payload →
   FIFO integral (`pop[i].seq == i`), `pushed == popped`, `dropped == 0`.
2. Reutilização dos slots: capacity 4, 10.000 eventos intercalados → integridade por
   checksum por evento (payload íntegro após milhares de reescritas do mesmo slot).
3. Fronteira do contador: turn/estatísticas usam `u64` com incremento de 1 por uso de
   slot — a virada exigiria ≥ 2^64 operações (séculos em qualquer taxa realista);
   em vez de uma virada inalcançável, o teste semeia turnos adjacentes à fronteira do
   `u64` (capacity 2, `next = u64::MAX−6`, valores 2^64−6..2^64−2) e valida as
   comparações `wrapping_sub` nessa região — afirmação delimitada: *corretude para
   idx < 2^64, com a aritmética relativa verificada na fronteira*.
4. Descartes durante a recuperação: produtor satura o ring enquanto o consumidor está
   no protocolo `recover()` → ao final: `pushed − popped == queued`, `dropped`
   contabilizado, nenhuma nota ativa (All-Notes-Off executado), CAS do contador termina
   em sucesso no próximo passe.
5. Encerramento com eventos pendentes: `Drop` do produtor com k eventos no anel →
   consumidor processa exatamente k (sem perda pendente) OU os descarta com `lost`
   contabilizado (com perda), executa a varredura e encerra silencioso.
6. `unsafe_code = "forbid"`: `cargo clippy`/`cargo build` falham se qualquer `unsafe`
   aparecer (lint de workspace); o módulo não contém blocos `unsafe`.

### D-R05.4 — `NullSynth`

- `NullSynth::new(sample_rate)` — todas as notas/controladores são aceitos e
  descartados; `render` escreve zeros. Guarda contadores internos de eventos
  entregues (`note_ons/note_offs/ccs/silence_frames`) para testes headless.
- Papel: CI/headless nos 3 SOs, teste de topologia de áudio sem SoundFont e
  base do benchmark de taxa de callback (R06).

### D-R05.5 — Fora de escopo em R05

- `cpal`, dispositivo de saída, SoundFont e `rustysynth` (R06, atrás da auditoria
  `DEC-02` e aprovação do Maintainer); medição de latência e2e (R06/R07, D10);
  qualquer alteração no `rp-freeplay` (R06 o conectará ao `NullSynth` + `cpal`).

## Consequências

- `rp-freeplay` continua funcionando sem mudanças em R05 (o áudio entra em R06).
- CI: `rp-synth` entra na suíte headless dos 3 SOs; `cargo deny` revalidado.
- `Cargo.lock` é atualizado apenas nesta rodada (um executor por vez em `engine/`,
  conforme coordenação do Eduardo).
- Critérios de aceite da R05: testes unitários do ring (concorrência com 2 threads
  reais, contagem de descartes, ordem FIFO) + `NullSynth` (silêncio e contadores) +
  clippy/fmt/`cargo deny` verdes + OhMyRust audit sem regressão de score.

## Pendências registradas

- Auditoria `rustysynth`/SoundFont (Étienne, `DEC-02`/`DEC-03`) antes de qualquer
  dependência de síntese real.
- Política de cache Rust (Étienne, branch `research/rust-cache-policy`, Berrio) —
  pode afetar o CI desta rodada; coordenação via Eduardo antes de tocar `.github/`.

## Ambiência da equipe (08/12/2026)

- Berrio: Debian 13, 4 CPUs, 7,8 GiB RAM, ~16 GB livres, Rust 1.100.1, Laravel CLI 0.5.2,
  Lefthook 2.3.1, Gitleaks 8.30.1, gh 2.106.1, hooks validados. Étienne e Laurent
  executam lá; **sem acesso mútuo aos worktrees** — comunicação via Eduardo/Maintainer.
- Desktop: OpenCode (motor musical + DevSecOps); testes físicos MIDI no Windows nativo.
- O `Cargo.lock` do checkout antigo (`~/code/larust-piano`) não será tocado; alterações
  locais preservadas conforme instrução.
