> **語言：** [Français](../../../fr/planning/grill-003/01-revised-roadmap.md) · [Português (BR)](../../../pt-BR/planning/grill-003/01-revised-roadmap.md) · [English (US)](../../../en-US/planning/grill-003/01-revised-roadmap.md) · **繁體中文**

# GRILL 003 —— 修訂路線圖 M0–M5 與第 2 階段範圍

- **參考：** `DEC-01` 至 `DEC-11` 審議（[ADR 0006](../../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md)、[ADR 0007](../../../../.ai/adr/0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md)）與 [GRILL 003 檔案](00-dossier.md)。
- **原則：** 可測試的垂直切片、受控的 v1 範圍（無靜默膨脹）、`rp-core` 核心 100% headless 且 `unsafe_code = "forbid"`。

---

## 1. v1 里程碑（M0–M5）

| 里程碑 | 核准的 v1 範圍 | 客觀出口條件 |
|---|---|---|
| **M0（R01–R02）** *(收尾中)* | `rp-core`、`rp-midi`（`Loopback` + `MidirBackend`）、`rp-midi-probe`、3 OS CI（`ADR 0005`）、Windows 裸機測試台 + AKAI MPK Mini Mk II（`D10`/`D13`）。 | 裸機 p50/p99 量測登錄於 `docs/*/benchmarks/m0-calibration.md`。 |
| **M1（R03–R04）** —— *鍵盤與 Free Play 視覺* | **2 天 `DEC-01` spike**（`egui`/`eframe` `wgpu`：AccessKit/鍵盤 + +35% i18n 斷行 + 60 fps）。`rp-core` 演進（通道 + 通道 9 GM、`ProgramChange`、`PitchBend`、`PedalState(u8)`、`rp-core::theory` 基礎）；`rp-render`（`VisualRole` 開放、簡單 88/音域縮放、標籤 `None`/`English` —— `DEC-05`）；實體 scancode `VirtualKeyboard`。 | MPK 或 PC 鍵盤在 < 1 影格內點亮按鍵；`DEC-01` spike 驗證。 |
| **M2（R05–R06）** —— *合成與 Free Play 聲音* | 在 `trait SynthEngine` 後稽核 `rustysynth`（授權、MSRV、傳遞依賴）+ CPU/品質基準（`DEC-02`）；`NullSynth` headless；**SPSC lock-free** MIDI→音訊 ring buffer；`cpal`；1 個經稽核的寬鬆授權 SF2（`DEC-03`）。 | Free Play 可聽見，且 e2e 延遲在 Windows 裸機上量測 p99（`DEC-10`）。 |
| **M3（R07–R08）** —— *序列器、落下音符與節拍器* | 防禦性 MIDI 解析器（嚴格上限、零 `unwrap()`、fuzzing）；`TempoMap` + 單調 `MusicalClock`（無 PLL）+ `latency_offset_us`；`FallingNotes` 含時間剔除與矩形上限；簡單 click 節拍器（`TimeSignature`，`DEC-07`）；60 fps 基準。 | `.mid` 檔案播放時，落下音符與音訊同步於 ≥ 60 fps 恆定且節拍器對齊。 |
| **M4（R09–R10）** —— *引導練習與本地曲庫* | `Watch & Listen` + `MelodyPractice`（評分嚴格 `CC64`、合成自由 —— `DEC-08`、`SilenceOnPause`）；`HandAssigner`（ME/MD/雙手）；本地 `.mid/.midi` 掃描器（symlink 防護、雙鍵 `file_sha256` + `chart_fingerprint`）；初始 DP/CC0 目錄 + CI 關卡（`DEC-03`）；`trait SessionSink` + SQLite 3 WAL local-first（`DEC-04`）。 | 100% 離線練習，含本地曲庫與 SQLite WAL 持久化。 |
| **M5（R11–R12）** —— *節奏、和弦、進度與 `laravel/`* | `RhythmPractice`（`DEC-08`）+ `SessionFact` + 基本進度；`ChordDetector` 含 slash-bass（`C/E`）預設開啟 + CC64（`DEC-06`）；`laravel/` 作為 DP/CC0 目錄發布器 + `SessionFact` 的單向 *append-only* 接收端（無本地路徑）（`DEC-04`、認證選配 `DEC-10`）；Terraform 部署。 | 100% 離線運作 + 單向同步與 Web 目錄運作。 |

---

## 2. 明確延後至第 2 階段（M6+）的範圍
- **模式與教學：** `Recital`、進階圖表（top-3 曲線）、逐音符細部遙測（`C16` 完整版）、`AutoShiftToBestOctave`。
- **理論與標籤（M4 後 / 第 2 階段）：** 固定與可動唱名（預設 `MinorSolfegeMode::LaBased` —— `DEC-06`）、音階級數（`1/2/3`）、八度、第 2 排標籤、額外縮放預設（`18`/`25`/`49`/`61`/`76`/`Custom`）。
- **MIDI 與音訊：** 外部 `MidiOutputBackend`、Key Lights（`D8`）、`SysEx`、`BankSelect`、多軌 `.mid` 錄音器、節拍器 7 種鼓組模式、使用者 SoundFonts 附 UI、PLL（僅在進入預錄音訊範圍時）。
- **格式與 UX：** `MusicXML`/`.kar`/樂譜、完整多點觸控（5 指和弦）、WCAG AAA、桌面 UI 的 3 語言完結、Linux/macOS 與行動裝置（iOS/Android）的完整發布/QA RT。
- **設計：** 專屬視覺識別（`DEC-11`），掛鉤於現有 `VisualRole` 權杖。
