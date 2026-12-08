> **Langue :** **Français** · [Português (BR)](../../../pt-BR/research/synthesia/05-concurrency.md) · [English (US)](../../../en-US/research/synthesia/05-concurrency.md) · [繁體中文](../../../zh-TW/research/synthesia/05-concurrency.md)

# RECON 008 — Concurrence et performances de Synthesia 10.9

Sources : imports statiques de Synthesia.exe (ev_57d087cb…), win10-midi.dll (ev_941667e6…),
vue d'ensemble Ghidra (ev_ff9d16f8… : 11 109 procédures), documentation publique.

## Threads et pools (CONFIRMÉ par les imports)

- KERNEL32 : `CreateThread`, thread pool (`CreateThreadpoolWork`, `SubmitThreadpoolWork`,
  `CloseThreadpoolWork`, `FreeLibraryWhenCallbackReturns`), `ExitThread`,
  `SetThreadAffinityMask`, `SetThreadPriority`, `SetPriorityClass`, `Sleep`,
  `SleepConditionVariableSRW`, `WaitForSingleObject(Ex)`.
- Primitives de synchronisation : verrous SRW (`InitializeSRWLock`,
  `Acquire/TryAcquire/ReleaseSRWLockExclusive`), variables de condition
  (`InitializeConditionVariable`, `Wake(All)ConditionVariable`), sections critiques
  (avec spin count), listes intrusives sans verrou (`InitializeSListHead`,
  `InterlockedPushEntrySList`).
- `CreateMutexW`, `CreateEventW`/`SetEvent`/`ResetEvent`.
- win10-midi.dll : PPL (Concurrency PPL — `_Schedule_chore`, `task`, etc.), `InitOnce*`
  (initialisation unique), callbacks COM agiles (`CoCreateFreeThreadedMarshaler`).

## Mémoire

- `HeapAlloc`/`HeapReAlloc`/`HeapFree`/`HeapCreate`/`HeapValidate`/`HeapCompact`,
  `GlobalLock`/`GlobalUnlock` (compatibilité), `VirtualAlloc`/`VirtualQueryEx` (réservation),
  mappage de fichiers (`CreateFileMappingW`/`MapViewOfFile`/`FlushViewOfFile`).
- Dans win10-midi.dll : `malloc/free` + tas WinRT (`Platform::Heap`).

## Preuve du volume de code

- Ghidra (ev_ff9d16f8…) : 11 109 procédures définies dans ~4,19 Mo de `.text` — application
  native volumineuse, monolithique (SANS signatures/symboles : pas de PDB ; `dbghelp` importe
  uniquement `MiniDumpWriteDump` pour les minidumps en cas de plantage).

## Goulots d'étranglement observables (preuves publiques, non internes)

- Journal des modifications 10.9 : « Major label performance improvement (for better battery life and fewer
  stutters) » — le rendu des étiquettes représentait un coût notable par image.
- Journal des modifications 10.8 : « The song list should load about 100x faster » — le chargement de la
  liste des morceaux était un goulot d'étranglement historique.
- Ces deux éléments indiquent une sensibilité au coût par image et aux E/S de catalogue. Aucune analyse
  interne des goulots d'étranglement (profileurs/compteurs) n'a été effectuée — cela exigerait une exécution
  (interdite).

## Limitations

- Les comptages de fonctions de Ghidra couvrent uniquement les procédures définies (ev_87be2b4b…) ;
  des fonctions non identifiées peuvent exister.
- L'architecture interne des threads (quels threads existent, affinités réelles à l'exécution) n'est PAS
  observable statiquement ; les imports prouvent la capacité, non la conception.
