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
  - contadores `pushed/popped/dropped: AtomicU64` (`Relaxed`, semântica `MidiStats`);
    fechamento detectável (produtor desligado ⇒ `closed`, sem bloqueio).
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

### D-R05.6 — Descartes e notas presas (NoteOff perdido)

Um `NoteOff` descartado deixaria a nota soando para sempre (nota presa) — na síntese
(R06) e no destaque visual da M1. Tratamento em três camadas:

1. **Dimensão do risco:** `capacity = 2048` (≥ 10 s de evento contínuo a 200 eventos/s);
   a fila da M0/R02 recebeu **0 descartes** em jogo físico real (dossiê de calibração),
   então o caso é patológico, não rotineiro.
2. **Detecção:** o produtor marca `lost: AtomicBool` no primeiro descarte e incrementa
   `dropped`; o consumidor lê o flag junto com o `drain` (custo O(1) por callback).
3. **Recuperação à prova de falhas (política fail-safe):** ao observar `lost == true`,
   a thread de áudio executa **varredura All-Notes-Off** — `note_off` explícito em todas
   as notas ativas (ou CC 123, se o backend suportar) e o `PianoState` da sessão é
   sincronizado (sounding → 0). O flag é limpo após a varredura. Nota presa é impossível
   por construção: o pior caso é um pip silenciado em excesso, nunca uma nota infinita.
4. **Fechamento:** produtor encerrado (thread morta/`--sandbox` interrompido) ⇒
   consumidor também varre All-Notes-Off uma vez e para drenar — a sessão termina
   silenciosa.

Registro em `MidiStats`-like: `dropped_events` do ring é reportado junto ao da fila de
software; a distinção "software vs driver/hardware" (pitfall do probe) permanece.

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
