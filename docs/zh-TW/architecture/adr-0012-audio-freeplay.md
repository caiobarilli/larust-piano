> **語言：** [Français](../../fr/architecture/adr-0012-audio-freeplay.md) · [Português (BR)](../../pt-BR/architecture/adr-0012-audio-freeplay.md) · [English (US)](../../en-US/architecture/adr-0012-audio-freeplay.md) · **繁體中文**

# ADR 0012 — 即時音訊引擎強健性與 Freeplay 體驗（GRILL 005）

- **標準參照：** [`.ai/adr/0012-robustesse-moteur-audio-et-freeplay-grill-005.md`](../../../.ai/adr/0012-robustesse-moteur-audio-et-freeplay-grill-005.md)
- **狀態：** 已核准（GRILL 005 — 決策 1 至 6，採逐階段個別授權之漸進式實作）
- **日期：** 2026-12-08
- **決策者：** Maintainer
- **審查：** AGY（Gemini 4 Neon Medium）；由 **Fourier — L'Ingénieur du Son** 與 **Pascal — L'Architecte du Système**（`gemini-4-hydrogen-medium`）完成兩輪對抗式審查
- **完整保留之既有 ADR：** [ADR 0003](../../../.ai/adr/0003-motor-musical-m0-r01.md)、[ADR 0005](../../../.ai/adr/0005-midi-fisico-e-calibracao-m0-r02.md)、[ADR 0006](../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md)、[ADR 0007](../../../.ai/adr/0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md)、[ADR 0008](../../../.ai/adr/0008-synth-engine-e-ring-spsc-m2-r05.md)、[ADR 0011](../../../.ai/adr/0011-arquitetura-sintese-rustysynth-e-soundfonts-sf2.md)。

---

## 1. 背景與原生 Windows 實測觀察

於**原生 Windows** 使用 **AKAI MPK Mini** 與 **MuseScore General** SoundFont（SHA-256 已驗證）進行首次實機驗證時，應用程式成功開啟並發聲，但暴露出六項問題：（1）可察覺的按鍵延遲、（2）體感音量過低、（3）鍵盤力度（*velocity*）靈敏度不佳、（4）未連接 MIDI 裝置時 Freeplay 無法開啟、（5）以滑鼠點擊虛擬琴鍵無聲、（6）介面缺乏足夠的按鍵力度視覺回饋。

開發期間使用 **AKAI MPK Mini**；**88 鍵 Casio** 保留供最終驗證；**原生 Windows** 作為實體延遲量測之基準環境。

---

## 2. 已證實事實、假設與 GRILL 005 貢獻

### 2.1 程式碼與鎖定相依套件中之已證實事實

- **MIDI 路徑與 WASAPI：**
  - `rp_freeplay.rs:117-131` 在中繼 `mpsc::sync_channel`（`midir_backend.rs:84-94`、`inbound.rs:115`）之後以 `thread::sleep(500 µs)` 輪詢。
  - `cpal 0.17.3`（`wasapi/device.rs:705-712, 1230-1235`，**Fourier** 第 1 輪審計、**Pascal** 第 2 輪確認）以 WASAPI v1 共享模式（`IAudioClient::Initialize`，`hnsPeriodicity = 0`）初始化，受限於 Windows `DefaultDevicePeriod` 下限（約 10 ms）。單靠 `BufferSize::Fixed` 無法壓低該下限。
  - `cpal 0.17.3`（`Cargo.toml:145-147, 214-216`，**Pascal** 第 2 輪審計）：`audio_thread_priority` 引入歷史授權為 `MPL-2.0` 之相依套件，不在 `engine/deny.toml` 允許清單內。
- **`rustysynth 1.3.8` 內部相對衰減（Fourier 第 1 輪審計）：**
  - `master_volume = 0.5`（`-6.02 dB`）、`channel_gain = (volume * expression)^2`（`-4.42 dB`）、中央聲像 `cos(π/4)`（`-3.01 dB`）：在力度與 SoundFont 之前即有 **`-13.45 dB` 固定相對衰減**，而 `velocity = 64` 經 `(v/127)^2`（`voice.rs:141`）再增加 **`-11.91 dB`** 相對衰減。*此為 dB 相對衰減，並非以 dBFS 實測之絕對輸出電平。*
  - `NON_AUDIBLE = 1.0e-3`（`-60 dB`，`soundfont_math.rs:11`、`voice.rs:194`）會立即切斷極輕觸鍵（`v <= 4..8`）。
  - **Fourier / Pascal** 第 2 輪交叉驗證：`BiQuadFilter` 於音量包絡結束後即停止處理（`voice.rs:202`）；靜音期間持續性次正規浮點數（denormals）風險集中於 `Reverb` 的 `AllPassFilter`（`reverb.rs:328-391`）。
- **已證實之功能與架構缺陷（技術檔案 + Pascal 第 1 輪審計）：**
  - 無 MIDI 即結束程式（`rp_freeplay.rs:283-286`）；缺少滑鼠命中測試（`rp_freeplay.rs:465-537`）；以 `ActiveNotes([bool; 128])` 取代 `PianoState`（`keyboard.rs:212-236`、`rp_freeplay.rs:486, 525`）。
  - 音訊回退時遺失真實 `SpscConsumer`（`rp_freeplay.rs:220-243`）；`SPSC_CAPACITY = 512` 而非 `2048`（`rp_freeplay.rs:24`）；`switch_midi_port` 於 UI 執行緒同步 `join()` 且未發送 `note_off_all`（`rp_freeplay.rs:388-407`）；`EngineSwapSlots` 於每次 RT 回呼呼叫 `try_lock` 與 `mpsc::try_send`（`output.rs:206-266, 375-377`）；多聲道 `frames > 4096` 靜默截斷（`output.rs:388-403`）；無條件 ~120 Hz 重繪（`rp_freeplay.rs:540`）。

### 2.2 待實證量測之假設

1. 原生 Windows 端到端延遲各段拆解（`midir -> SPSC -> WASAPI -> DAC`），以及移除 `sleep(500 µs)` 後是否達成 `<= 10 ms` 標稱 / `p99 <= 20 ms`。
2. `MuseScore_General.sf2` 與 `FluidR3_GM.sf2` 之實測絕對電平（Peak dBFS、dBTP、RMS、LUFS）。
3. AKAI MPK Mini（`N >= 100`）與最終驗證時 88 鍵 Casio 之實際力度直方圖。
4. 啟用殘響時音符後 10 秒靜音之 `CPU_silence / CPU_active` 比值。

### 2.3 自 `georgi/dsp-for-vibecoders` 吸收之知識

選擇性採用 [`georgi/dsp-for-vibecoders`](https://github.com/georgi/dsp-for-vibecoders) 準則：明確契約與單位區分（`dB`、`dBFS`、`dBTP`、`LUFS`，第 1 章）；嚴格即時安全、虛擬鍵盤專用 SPSC 與 `AtomicU32` 電平表（第 2 章）；乾淨增益結構且不使用未抗混疊的樸素削波器（第 3、4、7 章）；逐樣本平滑 `alpha = exp(-1/(tau*fs))`（第 5 章）；反 Goodhart 測試框架與 `p50/p99/p99.9/max` 尾端延遲（第 11、12 章）；超大緩衝區分段處理（第 13 章）；等響度盲聽驗證（第 14 章）；Zone 1 / Zone 2 分層（第 15 章）。

---

## 3. 已核准決策

1. **漸進式實作順序（每一階段開始前皆須 Maintainer 個別核准）：**
   - **增量 1：** 僅限儀器化量測與基線診斷（不執行任何 P0 功能修正）。
   - **增量 2：** Freeplay 獨立開啟、滑鼠互動、直通 MIDI 路徑（`midir` -> `SpscProducer`）、第二組 SPSC 環與同通道 `[u8; 128]` 防衝突位元遮罩、基於 `PianoState` 之視覺回饋、事件驅動重繪與已識別缺陷修正。
   - **增量 3：** 增益結構（平滑 `MasterGain` + 電平量測）、力度曲線（`VelocityCurve`）與音質強化。
   - **增量 4：** 原生 Windows 實體調校驗證（先 AKAI MPK Mini，後 88 鍵 Casio）與 `ADR 0011` 門檻評估。
2. **`MasterGain` 與限制器：** 可調且逐樣本平滑之 `MasterGain` 搭配峰值與削波量測（`AtomicU32`）。僅於具備實證依據時引入限制器；未具實證依據與明確核准前不得引入 lookahead。
3. **`VelocityCurve`：** 預設為 `Neutral`（保持 MIDI `0..=127` 真實恆等映射）；提供包含 `Mini-Keys` 在內之可組態曲線；任何最小下限（對應 `NON_AUDIBLE`）皆須顯式設定且與 `Neutral` 分離。
4. **滑鼠力度：** 依琴鍵內垂直位置 Y 決定（上方輕柔、下方強勁），並保證於滑奏、移出視窗或失去焦點時發送 `NoteOff`。
5. **既有約束維持不變：** `ADR 0011` 與 `ADR 0006 DEC-09` 針對 WASAPI、`IAudioClient3`、`timeBeginPeriod`、`audio_thread_priority`、`rustysynth`、`cpal`、`unsafe_code = "forbid"` 及 `engine/deny.toml` 之規範完整保留；不啟動 M3/R07。
6. **強制技術保留條款：**
   - `EngineSwapSlots` 的 `AtomicBool` 快速路徑並未完全移除音訊路徑中之互斥鎖；只要回呼內仍存在 `try_lock`，即不得宣稱為 *lock-free*。
   - 嚴格區分相對衰減（`dB`）與絕對輸出電平（`dBFS`），不得將估算值表述為實測數據。
   - 嚴格區分已證實事實、假設與決策。
