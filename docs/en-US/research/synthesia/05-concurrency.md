> **Language:** [Français](../../../fr/research/synthesia/05-concurrency.md) · [Português (BR)](../../../pt-BR/research/synthesia/05-concurrency.md) · **English (US)** · [繁體中文](../../../zh-TW/research/synthesia/05-concurrency.md)

# RECON 008 — Synthesia 10.9 Concurrency and Performance

Sources: static imports of Synthesia.exe (ev_57d087cb…), win10-midi.dll (ev_941667e6…),
Ghidra overview (ev_ff9d16f8…: 11,109 procedures), public documentation.

## Threads and Pools (CONFIRMED by imports)

- KERNEL32: `CreateThread`, thread pool (`CreateThreadpoolWork`, `SubmitThreadpoolWork`,
  `CloseThreadpoolWork`, `FreeLibraryWhenCallbackReturns`), `ExitThread`,
  `SetThreadAffinityMask`, `SetThreadPriority`, `SetPriorityClass`, `Sleep`,
  `SleepConditionVariableSRW`, `WaitForSingleObject(Ex)`.
- Synchronization primitives: SRW locks (`InitializeSRWLock`,
  `Acquire/TryAcquire/ReleaseSRWLockExclusive`), condition variables
  (`InitializeConditionVariable`, `Wake(All)ConditionVariable`), critical sections
  (with spin count), lock-free intrusive lists (`InitializeSListHead`,
  `InterlockedPushEntrySList`).
- `CreateMutexW`, `CreateEventW`/`SetEvent`/`ResetEvent`.
- win10-midi.dll: PPL (Concurrency PPL — `_Schedule_chore`, `task`, etc.), `InitOnce*`
  (one-time initialization), agile COM callbacks (`CoCreateFreeThreadedMarshaler`).

## Memory

- `HeapAlloc`/`HeapReAlloc`/`HeapFree`/`HeapCreate`/`HeapValidate`/`HeapCompact`,
  `GlobalLock`/`GlobalUnlock` (compatibility), `VirtualAlloc`/`VirtualQueryEx` (reservation),
  file mapping (`CreateFileMappingW`/`MapViewOfFile`/`FlushViewOfFile`).
- In win10-midi.dll: `malloc/free` + WinRT heap (`Platform::Heap`).

## Code Volume Evidence

- Ghidra (ev_ff9d16f8…): 11,109 defined procedures in ~4.19 MB of `.text` — large, monolithic
  native application (NO signatures/symbols: no PDB; `dbghelp` imports only
  `MiniDumpWriteDump` for crash minidumps).

## Observable Bottlenecks (Public Evidence, Not Internal)

- 10.9 changelog: "Major label performance improvement (for better battery life and fewer
  stutters)" — label rendering was a significant per-frame cost.
- 10.8 changelog: "The song list should load about 100x faster" — song list loading was a
  historical bottleneck.
- Both point to sensitivity to per-frame cost and catalog I/O. Internal bottleneck analysis
  (profilers/counters) was NOT performed — it would require execution (prohibited).

## Limitations

- Ghidra function counts cover defined procedures only (ev_87be2b4b…);
  unidentified functions may exist.
- Internal threading architecture (which threads exist, actual runtime affinities) is NOT
  statically observable; imports prove capability, not design.
