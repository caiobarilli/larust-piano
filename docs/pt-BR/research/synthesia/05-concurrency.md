> **Idioma:** [Français](../../../fr/research/synthesia/05-concurrency.md) · **Português (BR)** · [English (US)](../../../en-US/research/synthesia/05-concurrency.md) · [繁體中文](../../../zh-TW/research/synthesia/05-concurrency.md)

# RECON 008 — Concorrência e desempenho do Synthesia 10.9

Fontes: import estático do Synthesia.exe (ev_57d087cb…), win10-midi.dll (ev_941667e6…),
overview Ghidra (ev_ff9d16f8…: 11.109 procedimentos), docs públicas.

## Threads e pools (CONFIRMADO por imports)

- KERNEL32: `CreateThread`, thread pool (`CreateThreadpoolWork`, `SubmitThreadpoolWork`,
  `CloseThreadpoolWork`, `FreeLibraryWhenCallbackReturns`), `ExitThread`,
  `SetThreadAffinityMask`, `SetThreadPriority`, `SetPriorityClass`, `Sleep`,
  `SleepConditionVariableSRW`, `WaitForSingleObject(Ex)`.
- Primitivas de sincronização: SRW locks (`InitializeSRWLock`,
  `Acquire/TryAcquire/ReleaseSRWLockExclusive`), condition variables
  (`InitializeConditionVariable`, `Wake(All)ConditionVariable`), critical sections
  (com spin count), listas intrusivas lock-free (`InitializeSListHead`,
  `InterlockedPushEntrySList`).
- `CreateMutexW`, `CreateEventW`/`SetEvent`/`ResetEvent`.
- win10-midi.dll: PPL (Concurrency PPL — `_Schedule_chore`, `task` etc.), `InitOnce*`
  (inicialização única), callbacks COM ágeis (`CoCreateFreeThreadedMarshaler`).

## Memória

- `HeapAlloc`/`HeapReAlloc`/`HeapFree`/`HeapCreate`/`HeapValidate`/`HeapCompact`,
  `GlobalLock`/`GlobalUnlock` (compat), `VirtualAlloc`/`VirtualQueryEx` (reserva),
  mapeamento de arquivo (`CreateFileMappingW`/`MapViewOfFile`/`FlushViewOfFile`).
- Em win10-midi.dll: `malloc/free` + heap WinRT (`Platform::Heap`).

## Evidência de volume de código

- Ghidra (ev_ff9d16f8…): 11.109 procedimentos definidos em ~4,19 MB de `.text` — aplicação
  nativa grande, monolítica (SEM signatura/símbolos: sem PDB; `dbghelp` importa apenas
  `MiniDumpWriteDump` para minidumps em falha).

## Gargalos observáveis (evidência pública, não interna)

- Changelog 10.9: "Major label performance improvement (for better battery life and fewer
  stutters)" — renderização de labels era custo relevante por frame.
- Changelog 10.8: "The song list should load about 100x faster" — carregamento da lista de
  músicas foi gargalo histórico.
- Ambos indicam sensibilidade a custo por frame e a I/O de catálogo. Análise interna de gargalos
  (profilers/contadores) NÃO realizada — exigiria execução (proibida).

## Limitações

- Contagens de funções do Ghidra cobrem apenas procedimentos definidos (ev_87be2b4b…);
  funções não identificadas podem existir.
- Arquitetura de threads interna (quais threads, afinidades reais em runtime) NÃO observável
  estaticamente; os imports provam a capacidade, não o desenho.
