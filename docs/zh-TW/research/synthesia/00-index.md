> **語言：** [Français](../../../fr/research/synthesia/00-index.md) · [Português (BR)](../../../pt-BR/research/synthesia/00-index.md) · [English (US)](../../../en-US/research/synthesia/00-index.md) · **繁體中文**

# 技術檔案 —— Synthesia 10.9（La Rust Piano 的知識基礎）

RECON 001–009｜更新：RECON 009｜目標：`_ref\Synthesia\`（靜態、唯讀）
此處不複製任何專有程式碼、擷取任何資源或任何啟用機制。

## 文件

- [01-midi.md](01-midi.md) —— win10-midi.dll（WinRT）、WINMM、3 個 MIDI backend、裝置探索
- [02-audio-engine.md](02-audio-engine.md) —— BASS/BASSMIDI、H1 已確認、soundfonts、事件
- [03-graphics.md](03-graphics.md) —— OpenGL/WGL + GDI+ + GDI32、.rsrc ~14 MB、FallingNotes
- [04-timing.md](04-timing.md) —— QPC/QPF、timeBeginPeriod、事件同步
- [05-concurrency.md](05-concurrency.md) —— 執行緒/池/鎖、記憶體、公開瓶頸
- [06-learning-experience.md](06-learning-experience.md) —— 練習模式（公開文件）
- [07-architecture-map.md](07-architecture-map.md) —— 子系統地圖、流程、缺口
- [08-deep-analysis-recon009.md](08-deep-analysis-recon009.md) —— Ghidra 定向分析
  （MidiComm_bass 載入器、VSync、QPC、學習統計）

## 已確認的發現（含 REA 證據）—— RECON 009 加入 C13–C16

| # | 發現 | 證據 |
|---|---|---|
| C13 | BASS 中央載入器：FUN_140333e70 = MidiComm_bass.cpp —— LoadLibraryW(bass.dll→bassmidi.dll) + 按符號 GetProcAddress、查詢 BASS_MIDI_GetVersion、優雅降級（「built-in synth unavailable」/「Disabling built-in synth」）、版本過濾（「Unexpected BASS version. We want <X>」；拒絕「BASSMIDI <=2.4.14」） | ev_2938dcaf… + facets（strings/names/callers） |
| C14 | VSync：FUN_1401277f0 解析 wglGetExtensionsStringEXT、測試 WGL_EXT_swap_control 並啟用 wglSwapIntervalEXT；執行緒安全的初始化守衛 | ev_fb03866d…、ev_9d964284… |
| C15 | QPC：包裝器 FUN_140068c80 + 2 處直接使用（FUN_14038f360、FUN_14039406c）；與 win10-midi.dll 共用時鐘 | xrefs EXTERNAL:0x93、ev_4e5888a6… |
| C16 | 按設定檔的學習統計：statRhythm、statMelody、statTotalSongs、statFirstSong、statNotesHeld、statTotalNotes、statRecital、profileDetailsScreen（FUN_140325fe0，2,889 位元組） | ev_86acae76… |

| # | 發現 | 證據 |
|---|---|---|
| C1 | Synthesia.exe：PE32+ amd64、20,153,848 位元組、基底 0x140000000、9 個區段、.text 4,190,208 位元組、.rsrc 14,675,968 位元組；11,109 個程序、9,684 個字串（Ghidra 12.2） | ev_57d087cb…、ev_ff9d16f8… |
| C2 | 靜態匯入中有 16 個系統 DLL、386 個匯入、0 個延遲匯入 | ev_57d087cb… |
| C3 | H1：BASS+BASSMIDI 是合成/音訊引擎，動態載入（25 個 BASS_*/BASS_MIDI_* 符號以字串形式 + `bassmidi` + LoadLibrary*/GetProcAddress） | ev_57d087cb… + 字串掃描 008 |
| C4 | bassmidi.dll 僅為 BASS_FXReset 靜態匯入 bass.dll；主要整合經由附加元件契約（BASSplugin/BASS_PluginLoad）—— 假說機制（H4） | ev_87c19c11… |
| C5 | win10-midi.dll = Windows 10 MIDI 的 C++/WinRT 包裝器：11 個 winrt_* 匯出（init/open in/out/send/reset/port_count/name/is_bluetooth/free） | ev_e208f85e…、ev_941667e6… |
| C6 | Synthesia 中的三個 MIDI backend：WINMM（靜態）、WinRT（包裝器）、BASS（合成）—— 類別 MidiComm*/MidiState/Track/Event/Channel/Markers | ev_57d087cb… + 字串 |
| C7 | 裝置探索：SetupDi*（Synthesia.exe）+ CM_*（win10-midi.dll） | ev_57d087cb…、ev_941667e6… |
| C8 | 圖形堆疊：經 WGL 的 OpenGL + GDI32 + GDI+（文字/2D）；`wglSwap` 於執行期解析 | ev_57d087cb… + 字串 |
| C9 | 時間管理：QPC/QPF、GetTickCount(64)、timeBeginPeriod/endPeriod | ev_57d087cb… |
| C10 | 並行：執行緒、threadpool work、SRW 鎖、條件變數、無鎖 SList；WinRT 包裝器中的 PPL | ev_57d087cb…、ev_941667e6… |
| C11 | 版本：Synthesia 10.9（readme.html + synthesiagame.com） | 公開文件 |
| C12 | _ref\Synthesia 的 8 個檔案識別：RECON 002×004 指紋 = 8/8 | Session Assistant 驗證 |

## 部分確認的假說

- H1 → 已確認（C3）。H4（BASSplugin/PluginLoad 作為附加元件註冊）→ 合理，未觀察。
- H2（WS2_32 序數 8/9/14/15）與 H3（WinHTTP = 更新）→ **未**確認（ev_57d087cb…）。
- 經 midiOut 的發光鍵盤（公開文件）→ 與 `MidiCommOutWindows` 一致，機制未觀察。

## 未驗證的資訊

- 函式的內部語義（本階段未授權反編譯）。
- 25 個字串之外的 BASS 函式使用；實際組態參數。
- .rsrc 資源內容（受限制，未擷取）。
- 網路角色（H2/H3）；端點；商業啟用（受限制排除）。
- Notebook、樂譜、準確度評估的內部結構。

## 整體限制

- 靜態分析 + 公開文件：未觀察任何執行期行為；從未執行過 Synthesia。
- 字串以唯讀本地 ASCII 掃描擷取（無 REA evidence ID；方法記錄於 RECON 008）。
- Ghidra 計數僅涵蓋已定義元素（ev_87be2b4b…）。
- BASS 授權登錄為事實（非商業免費；商業付費）—— 未替 La Rust Piano 做任何架構決策（範圍外）。

## 未決點（建議的下一批 RECON）
1. 其餘定向反編譯（RECON 009 已涵蓋授權；剩餘預算）：渲染/場景迴圈（FallingNotes → GL）、Melody Practice 的實際-預期比較、MidiCommOutBass → BASS_MIDI_StreamEvents 橋接（逐事件串流）、音樂時鐘推導。
2. 解決 H2（WS2_32 序數）與 H3（WinHTTP）—— 若網路進入範圍。
3. .rsrc 資源清單（型別已在 ev_46effdf0…）—— 僅在明確授權下。
4. bass.dll/bassmidi.dll 的二進位版本（BASS_GetVersion 需要執行 —— 禁止）。
5. UTF-16 的「Notebook」/模式 —— Ghidra 定義的字串未涵蓋（清單缺口）。
