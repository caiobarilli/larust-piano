> **語言：** [Français](../../../fr/planning/grill-003/00-dossier.md) · [Português (BR)](../../../pt-BR/planning/grill-003/00-dossier.md) · [English (US)](../../../en-US/planning/grill-003/00-dossier.md) · **繁體中文**

# GRILL 003 —— 彙整檔案（音樂體驗與功能架構）

- **日期：** 2026-12-07
- **協調者：** Étienne — L'Artisan du Code
- **方法論：** 4 輪循序 × 4 個互補子代理（共 16 次參與：功能/UX、REA 7.0.0 靜態逆向 + Ghidra 12.2、獨立架構/實作、Devil's Advocate 批判稽核）。
- **治理：** 零專有程式碼複製、零資源擷取、零授權/保護分析，視覺識別保持**嚴格開放**（`DEC-11`）。
- **狀態：** `DEC-01` 至 `DEC-11` 決策已由 Maintainer 正式核准，並記錄於 [ADR 0006](../../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md) 與 [ADR 0007](../../../../.ai/adr/0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md)。

---

## 1. 10 張參考擷圖的涵蓋 `[OBS]`

| 擷圖 | 觀察畫面 | 關鍵控制與事實 | 輪次 |
|---|---|---|---|
| `IMG (1)` | 曲目練習選擇 | `Watch & Listen`、`Hands, colors & instruments`；3×3 網格（`Melody`、`Rhythm`、`Recital` × `0/10` MG、`0/10` MD、`0/15` 雙手 = 105 分）；4 個分頁（`Instructions`、`Progress Summary`、`Line Graph`、`Scores`）。PT-BR 預設：`0/10` 上緊湊換行與低對比。 | R3、R4 |
| `IMG (2)` | 設定 → `Avancé` + 側欄導航（8 節） | 7 個一般開關（`Reduce Motion`、`Particles`、`Fanfare`、`Benchmark` [譯為 `"Referência"`]、`Touchscreen`、`What's New`、`Recently Played`）+ 6 個 `Données MIDI` 開關（`Program Change`、`Bank Select`、`SysEx`、`Pedal`、`Zero Volume Key Lights`、`Force Unique Track Channels`）+ `Reset`。商業區塊自 La Rust Piano 排除。 | R1、R4 |
| `IMG (3)` | 設定 → `Gameplay` | 7 個 HUD 開關（`Menu Bar`、`Title`、`Score`、`Praise`、`Paused Prompt`、`Progress Loss`、`Auto-Hide Cursor`）；執行（`Play All Input`、`Note Volume`、`Background`、`Auto-Octave`、`Labels`、`High Contrast Labels`、`Silence on Pause`）；`Melody Practice`（`Continue when all held`、`Wrong notes stop song`、`Next-note helper dots`）。 | R3、R4 |
| `IMG (4)` | 設定 → `Morceaux` | 建立資料夾 `(None)`；受監看資料夾（`Desktop`、`Documents`、`Music`）；內建 `184` 首曲目；`Help` 與 `+` 動作。 | R3、R4 |
| `IMG (5)` | 設定 → `Périphériques musicaux` | 輸入：`Virtual Piano`（`18` 鍵）、`MPK Mini Mk II`（`25` 鍵）。輸出：`Built-in MIDI Synthesizer`（`All`）、`MPK Mini Mk II`（`Off`）、`Microsoft GS Wavetable Synth`（`All` —— 疊音/flanging 風險 `[INFERIDO]`）。 | R1、R4 |
| `IMG (6)` | `Free Play` —— GM 選擇器 + 頂欄 + 鍵盤 | 頂欄（`Record`、`- 120 BPM +`、`Metronome`、`Gear`、`Zoom`、`La`、`Fullscreen`）；16 個 GM 家族 × 8 = 128 種音色；鍵盤顯示 29 個可見鍵（`C3–E5`）、B/C 與 E/F 垂直標記。 | R1、R2 |
| `IMG (7)` | `Free Play` → 齒輪 | `Color & Instrument`、`Recorded Tracks`、`Chord Name`（+ 調內羅馬數字）、`Key Signature`（五度圈）+ `Major` → `C Major`。 | R2、R4 |
| `IMG (8)` | `Free Play` → 節拍器 | 音量（`100%`）+ `Disabled` 與 7 種節奏模式（`4/4 Rock 1/2/Off-beat/Bossanova`、`3/4 Rock Waltz 1/2`、`4/4 Clap`）。 | R1 |
| `IMG (9)` | `Free Play` → 放大鏡（縮放/音域） | 拖曳平移、5 個預設（`18`、`25`、`All 88`、`My Keyboard`、`Custom`；無 `61` 預設）、`-`/`+` 與 `◀`/`▶`。 | R2 |
| `IMG (10)` | `Free Play` → `La`（標籤） | 2 個分頁（`Key Labels` / `Note Labels`）、8 種模式（無、八度、虛擬映射 `A/W/S`、英文 `C/C#/D`、固定唱名、可動唱名、級數 `1/2/3`、簡名 `C/D/E`）、「僅我的音符」篩選（觀察到 PT-BR 文字溢出）、`Label Size`（`+0`）。 | R2、R4 |

---

## 2. REA + Ghidra 12.2 靜態證據彙整與 RECON 001–009 的對照 `[OBS]`

- **RECON 009 `C13` 的修正（`FUN_140333e70`）：** BASS 載入器**不**拒絕 `BASSMIDI <= 2.4.14`；`BASS_MIDI_GetVersion` 為選配，且該鏈僅在符號缺失時用於記錄。25 個 BASS 指標（`0x1405188a0..0x140518960`）已確認；短訊息經 `BASS_MIDI_StreamEvents(RAW|NORSTATUS)` 傳送，`SysEx` 在 `MidiCommOutBass` 中被排除，而 `BASS_ChannelSetSync(BASS_SYNC_STALL=6)` 僅用於擴充緩衝（`+4 ms`），從不呼叫 `BASS_ChannelGetPosition`。
- **RECON 009 `C15` 的修正（QPC 時鐘）：** `FUN_14039406c` 是 `__security_init_cookie`（CRT）。真正的音樂時鐘基於 `FUN_14038f360`（`QPC`）+ `FUN_14038f37c`（`QPF`）→ `FUN_1400063b0`（`steady_clock::now()`）→ `FUN_1400bdb50`（`60000000 / bpm`，暫停時凍結游標）—— 100% 純 QPC。
- **對照歷史文件的更新（R3）：** v10.9 中（`FUN_140018090`），`Gameplay.NoteWindowUs = 400000`（400 ms）、`NoteWindowUsAfterFirst = 30000`（30 ms）（舊 changelog 中為 `165/95 ms`）；內建 `184` 首曲目。
- **鍵盤、標籤與和弦（R2）：** 內部座標為毫鍵位（`0..52000`），標準實體比例（22.5 mm / 13 mm / 148 mm）；經 GDI+ HiDPI 點陣化的 182 個標籤封閉字典（`Label_win32.cpp`）；以 4096 項（`2^12`）的 O(1) 表偵測和弦，**無 slash-bass 記譜（`C/E`）**。
- **持久化與曲庫（R3）：** SQLite 3 WAL 混合模型（`users`、`settings WITHOUT ROWID`、`recorded_tracks`、`recorded_events`）+ XML（`scores` 15 欄、`songProgressCache`、`recentSongs`、`bookmarks2`、`folders`、`fingers`）+ SQLite `:memory:` FTS4 索引（`NATNOCASE`、MD5、10 索引）；進度計算為**最佳 3 次嘗試平均**（`FUN_140256190`）。
- **組態、主題、快捷鍵與 i18n（R4）：** 4 層共 157 鍵（預設 → `machine` → SQLite `settings` → `override`）；`Graphics.ReduceMotion` 查詢 `SPI_GETCLIENTAREAANIMATION (0x1042)`；XML 主題對照預設權杖驗證；`default_bindings` + `bindings` 合併快捷鍵；i18n XML 自動回退英文（解釋擷圖中的未翻譯字串）。
- **已承認的未知 `[DESCONHECIDO]`（不阻礙 clean-room）：** `.rsrc` 中 7 個 `beat*` 模式的二進位內容、6 個 MIDI 旗標的個別呼叫點、5 個 `blackOffsetMm` 偏移、`AutoShiftToBestOctave` 演算法、和弦樹中的 CC64 處理、`PlayingState::Update` 內部命中/未命中迴圈、`FUN_140255f40` 的權重、`<Binding>` 內的內部 MIDI 編碼。

---

## 3. 追溯矩陣（陣線 × 擷圖 × 路線圖）

| GRILL 003 陣線 | 擷圖 | `main` 狀態（`M0`）`[OBS]` | v1 目標（M0–M5）/ 第 2 階段（M6+） |
|---|---|---|---|
| **1. UX / 模式 / Free Play** | `IMG 1, 5, 6, 7` | M0 之外 | **v1：** 精簡 Free Play、`Watch & Listen`、`Melody`、`Rhythm`；**第 2 階段：** `Recital`、錄音。 |
| **2. 鍵盤與理論** | `IMG 6, 7, 9, 10` | `rp-core` 的 `PianoState`/`ActiveChord` | **v1：** `rp-core::theory`、簡單 88/音域縮放、標籤 `None`/`English`（M1）、scancode `VirtualKeyboard`、`ChordDetector` slash-bass + CC64（M5）；**第 2 階段：** 唱名、級數、擴充預設。 |
| **3. MIDI 與樂器** | `IMG 2, 5, 6` | `rp-midi`（單一 `midir` 輸入，無 `0xC0`/`0xE0`） | **v1：** `ProgramChange`、`PitchBend`、每通道 `PianoState`（通道 9 GM）、`PedalState(u8)`、內部合成；**第 2 階段：** MIDI-out、Key Lights（`D8`）、`SysEx`、`BankSelect`。 |
| **4. 音樂引擎** | `IMG 6, 8` | `Clock`/`FakeClock`、`mpsc::sync_channel` | **v1：** `TempoMap`、單調 `MusicalClock`（無 PLL）、簡單 click 節拍器（`TimeSignature`）、lock-free SPSC；**第 2 階段：** 7 種鼓組模式、`.mid` 錄音器。 |
| **5. 學習與評分** | `IMG 1, 3` | M0 之外 | **v1：** `rp-core` 中的純 `Evaluator`、評分嚴格 `CC64` / 合成自由、`HandAssigner`、`SessionFact`；**第 2 階段：** `Recital`、top-3 圖表。 |
| **6. 設定與無障礙** | `IMG 2, 3, 10` | 三語文件、無桌面 UI | **v1：** WCAG AA 4.5:1、`VisualRole` 權杖、`Reduce Motion`、鍵盤導航、型別化 i18n 鍵（+35%）；**第 2 階段：** 完整多點觸控、WCAG AAA、3 語言 i18n 完整版。 |
| **7. 曲庫與授權** | `IMG 4` | `laravel/` 0.2.0（`/version`） | **v1：** `.mid/.midi` 掃描器、雙鍵 `file_sha256` + `chart_fingerprint`、DP/CC0 目錄 + CI 關卡；**第 2 階段：** `MusicXML`/`.kar`。 |
| **8. 架構** | 全部 | `engine/` MIT + `unsafe_code="forbid"` + `deny.toml` | 見 [ADR 0006](../../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md)。 |
| **9. 視覺識別** | 全部 | 開放 | 經 `VisualRole` 解耦（`DEC-11`），零 Synthesia 複製。 |
| **10. 路線圖** | 全部 | M0/R01 已完成；M0/R02 實體待辦 | 見 [修訂路線圖](01-revised-roadmap.md)。 |

---

## 4. 架構批判修訂與核准決策（`DEC-01`–`DEC-11`）

1. **`DEC-01`（`D2-UI`）：** `rp-render` 之後 100% 資料的 `egui`/`eframe`（`wgpu`），附條件於 **2 天技術 spike**（AccessKit + 鍵盤導航、換行/擴充 +35% i18n、持續 60 fps）。
2. **`DEC-02`（`D3`）：** `engine/` 維持 `unsafe_code = "forbid"` 與嚴格 `deny.toml`；在任何 FFI/LGPL 例外之前，先對 `rustysynth` 進行稽核（授權、MSRV、傳遞依賴）並在 `trait SynthEngine` 後做 CPU/品質基準。
3. **`DEC-03`（`D9`）：** 1 個經稽核寬鬆授權的 `.sf2` SoundFont + 嚴格 DP/CC0 的初始目錄，由清單與 CI 關卡驗證。
4. **`DEC-04`（`D12`/`XXX-3`）：** **local-first SQLite 3（WAL）**架構置於 `trait SessionSink` 後。v1 中 `laravel/` 僅作為 DP/CC0 目錄發布器與 `SessionFact` 的單向 *append-only* 接收端（不上傳 `.mid`，無本地路徑）。
5. **`DEC-05`（`D7`）：** M1 僅交付 `None` 與 `English`（`C/C#/D`）；唱名、級數與八度延後至 M4 後。
6. **`DEC-06`（理論）：** `ChordDetector` 預設啟用 slash-bass（`C/E`）（可停用）與 `MinorSolfegeMode::LaBased`。
7. **`DEC-07`（MIDI/節拍器 v1）：** v1 含 MIDI 輸入 + 內部合成 + 簡單 click 節拍器；MIDI-out、Key Lights（`D8`）、`SysEx`、`BankSelect`、多軌錄音器與鼓組模式在第 2 階段。
8. **`DEC-08`（`D11`）：** v1 中 `Watch & Listen`、`MelodyPractice`（評分嚴格 `CC64`、合成自由）與 `RhythmPractice` → `SessionFact`；`Recital`、`MusicXML` 與進階圖表在第 2 階段。
9. **`DEC-09`（`D13`）：** 零 `unsafe`（`ADR 0005`），在 MPK 裸機測試台證明有懲罰性抖動之前，不使用 `timeBeginPeriod`。
10. **`DEC-10`（`D6`/`XXX-4`）：** 3 OS 持續 CI（`ADR 0005`）、v1 先以 Windows 做首次 RT 發布 QA、匿名本地設定檔（遠端認證僅 M5 選配）。
11. **`DEC-11`（視覺識別）：** 嚴格開放，經 `VisualRole` 解耦，直到專屬設計會話。

### 跨切安全與穩健性要求
- 防禦性 MIDI 解析器（大小/音軌/事件嚴格上限、零 `unwrap()`、CI fuzzing）。
- `SceneFrame` 中每影格的矩形上限，防「Black MIDI」檔案。
- 目錄掃描器的符號連結迴圈防護。
- 同步隱私：僅 `chart_fingerprint` + 聚合指標。
