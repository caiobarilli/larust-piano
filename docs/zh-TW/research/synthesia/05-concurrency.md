> **語言：** [Français](../../../fr/research/synthesia/05-concurrency.md) · [Português (BR)](../../../pt-BR/research/synthesia/05-concurrency.md) · [English (US)](../../../en-US/research/synthesia/05-concurrency.md) · **繁體中文**

# RECON 008 —— Synthesia 10.9 的並行與效能

來源：Synthesia.exe 的靜態匯入（ev_57d087cb…）、win10-midi.dll（ev_941667e6…）、
Ghidra 總覽（ev_ff9d16f8…：11,109 個程序）、公開文件。

## 執行緒與池（由匯入確認）

- KERNEL32：`CreateThread`、thread pool（`CreateThreadpoolWork`、`SubmitThreadpoolWork`、
  `CloseThreadpoolWork`、`FreeLibraryWhenCallbackReturns`）、`ExitThread`、
  `SetThreadAffinityMask`、`SetThreadPriority`、`SetPriorityClass`、`Sleep`、
  `SleepConditionVariableSRW`、`WaitForSingleObject(Ex)`。
- 同步原語：SRW 鎖（`InitializeSRWLock`、`Acquire/TryAcquire/ReleaseSRWLockExclusive`）、
  條件變數（`InitializeConditionVariable`、`Wake(All)ConditionVariable`）、critical sections
  （含 spin count）、無鎖侵入式清單（`InitializeSListHead`、`InterlockedPushEntrySList`）。
- `CreateMutexW`、`CreateEventW`/`SetEvent`/`ResetEvent`。
- win10-midi.dll：PPL（Concurrency PPL —— `_Schedule_chore`、`task` 等）、`InitOnce*`
  （一次性初始化）、COM 敏捷 callback（`CoCreateFreeThreadedMarshaler`）。

## 記憶體

- `HeapAlloc`/`HeapReAlloc`/`HeapFree`/`HeapCreate`/`HeapValidate`/`HeapCompact`、
  `GlobalLock`/`GlobalUnlock`（相容性）、`VirtualAlloc`/`VirtualQueryEx`（保留）、
  檔案映射（`CreateFileMappingW`/`MapViewOfFile`/`FlushViewOfFile`）。
- win10-midi.dll 中：`malloc/free` + WinRT 堆積（`Platform::Heap`）。

## 程式碼規模的證據

- Ghidra（ev_ff9d16f8…）：約 4.19 MB `.text` 中定義 11,109 個程序 —— 龐大的原生單體應用
  （無簽章/符號：無 PDB；`dbghelp` 僅匯入 `MiniDumpWriteDump` 用於崩潰時的 minidump）。

## 可觀察的瓶頸（公開證據，非內部）

- 10.9 變更日誌：「Major label performance improvement (for better battery life and fewer stutters)」
  —— 標籤渲染是顯著的每影格成本。
- 10.8 變更日誌：「The song list should load about 100x faster」—— 曲目清單載入曾是歷史瓶頸。
- 兩者顯示對每影格成本與目錄 IO 的敏感度。未做任何瓶頸的內部分析（profiler/計數器）
  —— 那需要執行（禁止）。

## 限制

- Ghidra 的函式計數僅涵蓋已定義程序（ev_87be2b4b…）；可能存在未識別函式。
- 執行緒的內部架構（哪些執行緒存在、執行期的真實親和性）**無法**靜態觀察；
  匯入證明的是能力，而非設計。
