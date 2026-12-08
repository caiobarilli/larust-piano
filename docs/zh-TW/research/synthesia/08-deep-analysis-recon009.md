> **語言：** [Français](../../../fr/research/synthesia/08-deep-analysis-recon009.md) · [Português (BR)](../../../pt-BR/research/synthesia/08-deep-analysis-recon009.md) · [English (US)](../../../en-US/research/synthesia/08-deep-analysis-recon009.md) · **繁體中文**

# RECON 009 —— 深度分析（Ghidra 12.2、概念性定向反編譯）

針對 `Synthesia.exe`（SHA-256 7fbfa73d…361f）的臨時 Ghidra 會議。本輪限制：
對機制的**概念性**理解 —— 本文件不重現任何反編譯程式碼，也不轉錄任何演算法；
僅記錄行為描述與命名事實。

## 音樂引擎 —— FUN_140333e70（MidiComm_bass.cpp）

5,074 位元組的程序（0x140333e70–0x140335241）、1,070 指令、36 區塊、31 個參照字串
（檔案夾 ev_2938dcaf…；facet 見下方）。發現：

- **識別**：參照編譯路徑 `C:\TeamCityAgent\work\…\src\Synthesia\midi\MidiComm_bass.cpp`
  —— Synthesia 的 BASS 模組名為 `MidiComm_bass`（與 MidiComm* 類別一致）。
- **載入序列**（由字串對程式體位址的參照證明）：
  `LoadLibraryW("bass.dll")` → 按符號 `GetProcAddress` → `LoadLibraryW("bassmidi.dll")` →
  同上 → 多次查詢 `BASS_MIDI_GetVersion`。
- **優雅降級**：字串「Unable to load bass.dll, built-in synth will be unavailable.」、
  「Unable to load bassmidi.dll, built-in synth will be unavailable.」、「Unable to find '<X>' in
  bass[.dll|midi.dll], built-in synth will be unavailable.」、「.  Disabling built-in synth.」
  → BASSMIDI 合成器即「內建合成器」，若載入失敗應用程式可在無它的情況下運行。
- **版本過濾**：「Unexpected BASS version.  We want <X>」（BASS）、「BASSMIDI <=2.4.14」
  （拒絕 BASSMIDI ≤ 2.4.14 —— 要求 > 2.4.14；確切目標文字在二進位中，作為證據引用而非自訂規範）。
  成功時「Found <version>」。
- 呼叫的外部函式：LoadLibraryW、GetProcAddress、FreeLibrary（KERNEL32）+ 約 26 個內部函式。
  呼叫者：0x14011d7a0、0x1402d4880、0x140336070（應用程式初始化路徑 —— 本輪未深入分析）。
- H4（經 BASSplugin/PluginLoad 註冊）：仍是可能機制；MidiComm_bass 載入器按符號使用
  明確 GetProcAddress（靈活載入的 BASS 主機模式）。本輪未觀察到外掛註冊的確認。

## 圖形管線 —— VSync：FUN_1401277f0（ev_fb03866d…、檔案夾 ev_9d964284…）

38 指令、8 區塊。`wglGetProcAddress`（OPENGL32）的解析器，取得
`wglGetExtensionsStringEXT` → 測試 `WGL_EXT_swap_control` 擴充 → 若存在，取回
`wglSwapIntervalEXT` 並將指標存入全域資料（DAT_140519d50/58）。
初始化由 C++ 執行緒安全守衛（`_Init_thread_header/_footer`）保護。
3 個呼叫者。意義：WGL context 的 VSync 動態設定，且僅在擴充存在時；
執行期套用的實際間隔**無法**靜態觀察。

## 時間引擎 —— QueryPerformanceCounter 的使用（xrefs ev 經 `xrefs`）

QPC 的 IAT 匯入（EXTERNAL:0x93）有 5 個參照：3 個程式碼位置
（0x140068cb3、0x14038f369、0x1403940c2）、1 個字串標籤（0x1403c90b9）、1 個 IAT。
FUN_140068c80（196 位元組）：QPC/QPF 包裝器（0 個直接呼叫者、9 個傳入參照 ——
可能是間接/虛擬使用）。FUN_14039406c（172 位元組）與 FUN_14038f360（25 位元組）：直接使用。
win10-midi.dll 也匯入 QPC（RECON 008）—— 高解析度時鐘在音訊與 MIDI 之間共用。
仍**未**觀察：音樂時間在哪推導（BASS 通道位置 vs 純 QPC）。

## 學習引擎 —— 統計畫面：FUN_140325fe0（ev_86acae76…）

2,889 位元組、629 指令、39 區塊、27 個參照字串。UI/狀態字串：
`statRhythm`、`statMelody`、`statTotalSongs`、`statFirstSong`、`statNotesHeld`、
`statTotalNotes`、`statRecital`、`profileDetailsScreen`、`anonymousUser`、`calculating`、
`table`、`titleText`、`footer`、`backButton`、`deleteButton`。
**詮釋（命名證據，非演算法）**：Synthesia 以類別保存按設定檔的統計 ——
節奏（rhythm）、旋律（melody）、曲目總數、第一首曲目（日期）、按住的音符
（sustain/held）、音符總數、演奏會。
「Notebook」未出現在 Ghidra 定義的字串中（UTF-16 或打包 —— 缺口；RECON 008 的本地
ASCII 掃描找到了 `Notebook`，可能在 UTF-8/不同區塊）。
評分準則與錯誤：本輪**未**驗證（實際-預期比較函式未定位；需要超出預算的進一步搜尋）。

## 並行 —— 定向觀察

即使在小模組（VSync）中也有執行緒安全的初始化守衛 —— 一致的受保護靜態初始化模式
（C++ `_Init_thread_*`）。
BASS 載入器集中載入與卸載（呼叫者中的 FreeLibrary）—— 乾淨關閉。
本輪沒有超出 RECON 008 的新執行緒資料。

## 預算與透明度

MCP 呼叫：~74（**超過** 60 上限 —— 成本來自檢視 facet/檔案夾 schema 與
analyze_function + get_evidence_bundle 字串）。時長：約 50 分鐘（上限 60）。
Ghidra 會議僅開啟一次並以 close_binary 關閉（清理 OK）。
反編譯僅用於概念閱讀；未複製或重現任何內容。
