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

### D-R05.3 — Ring buffer SPSC lock-free em `rp-midi::spsc` (novo módulo)

- `SpscRing::<T>::new(capacity) -> (SpscProducer<T>, SpscConsumer<T>)`, buffer
  pré-alocado de capacidade fixa (potência de 2), indexação por máscara.
- Implementação **100 % segura** (sem `unsafe`): por-slot estado atômico (turno
  par/ímpar estilo Lamport) + `UnsafeCell<MaybeUninit<T>>`; `Ordering::AcqRel/Acquire`
  nos índices; `Send/Sync` derivados por bounds `T: Send`.
- `SpscProducer::push(T) -> Result<(), T>` (não-bloqueante); em fila cheia o produtor
  **conta o descarte** em contador atômico (semântica idêntica a `MidiStats`, mantendo
  o significado "descarte de software apenas").
- `SpscConsumer::drain(impl FnMut(T))` — drena todos os itens disponíveis (padrão
  `drain_events` existente); contadores `pushed/popped/dropped` legíveis por ambos
  os lados (`AtomicU64`, `Relaxed` para estatística).
- Motivo de não reutilizar `std::sync::mpsc::sync_channel` do `inbound.rs`: `mpsc`
  usa locks internos e não garante SPSC O(1) determinístico na thread de áudio; o
  requisito D10 exige fila auditável e lock-free. A fila existente do `MidirBackend`
  permanece intocada (input → thread de coleta); o ring é o elo **coleta → áudio**.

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
- Política de cache Rust (Étienne, branch `research/rust-cache-policy`) — pode afetar
  o CI desta rodada; coordenação via Eduardo antes de tocar `.github/`.
