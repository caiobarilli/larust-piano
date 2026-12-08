> **語言：** [Français](../../../fr/planning/grill-002/02-proposed-architecture.md) · [Português (BR)](../../../pt-BR/planning/grill-002/02-proposed-architecture.md) · [English (US)](../../../en-US/planning/grill-002/02-proposed-architecture.md) · **繁體中文**

# GRILL 002 —— 建議架構

前提：PHP 不在應用程式內（Laravel = 以程序分隔的 Web 平台）；乾淨實作；簡單至上；行動裝置未來為條件式（非活躍前提）。

## Rust 工作區（原生桌面應用程式，單一二進位）

| Crate | 職責 | 關聯決策 |
|---|---|---|
| `rp-core` | `MidiEvent` + 音符/踏板狀態機（CC64/66/67）+ `evaluator`（預期×實際 → 事實）+ **trait `Clock`**（QPC 型為權威；串流位置僅校正） | D10、D11；Synthesia doc 07 缺口 3 = 我們的明確選擇 |
| `rp-midi` | **trait `MidiBackend`**（enumerate/open_in/open_out/send/close）+ midir-WinMM backend + 腳本化 loopback（測試） | D4、D6 |
| `rp-synth` | **trait `SynthEngine`**（初始化/版本、SF2 載入、事件注入、分塊渲染、headless/null）+ FluidSynth-DLL（動態連結）+ headless null（fail-fast，概念 C13） | D3、D9、D13 |
| `rp-render` | 場景以**資料描述**（層：背景→音符→鍵盤→標籤）+ 時間剔除 + 批次 → 由 egui 消費；可離屏測試 | D2、D7；渲染淘汰準則在 M3 前預先寫定 |
| `rp-app` | egui/eframe 視窗、本地組態、組裝、M0–M5 | D2 |

## Laravel 平台（以程序分隔）
- 曲目目錄（MIDI 匯入；MusicXML 第 2 階段）、設定檔、進度 —— SQL 為權威真值來源。
- 與應用程式的契約：**2 個版本化的 HTTP JSON 端點**（`v` 欄位）：GET 目錄/設定檔；POST 會話事實（冪等，以 `session_id` 去重，練習結束時）。絕不逐音符上網傳輸。
- **離線**：本地 APPEND-ONLY 原始事實佇列 + 回線後同步。**無**讀取快取且**無** SQLite 作為第二真值來源（DA 2 的裁決 X5/X6 —— 簡單至上）。

## 主要流程
1. 裝置（MPK，經 midir 的 WinMM）→ `MidiEvent` → 音符/踏板狀態 → `evaluator`/`synth-out`（FluidSynth）→ cpal（輸出）——全在 Rust 程序內，依領域分執行緒（音訊/渲染/MIDI），MIDI 與音訊之間為 lock-free SPSC 佇列。
2. 渲染：`Clock` → 場景（按時間視窗剔除）→ egui 繪製 → backend 的 VSync 附計時器備援。
3. 會話結束：事實 → POST Laravel（線上）或本地佇列（離線）→ 進度/Web 畫面。

## 持久化
- 權威：Laravel+SQL（目錄、設定檔、進度）。
- 應用程式：本地組態（裝置、偏好、SF2 覆蓋路徑）+ append-only 離線佇列。

## 安全（公開作品集）
- 無內建密鑰；無遙測；目錄下載經 HTTPS 自我們自己的網域；無啟用機制（非商業）；應用程式更新：不在 v1（手動安裝）。`Session/ID` 在應用程式內產生；除使用者選擇的設定檔別名外無個人資料。

## 可測試性
- CI 中的假 `Clock`；腳本化 MIDI loopback；headless 合成器（null）；場景以資料描述 → 離屏斷言；evaluator 含固定 MIDI 案例（含被 CC64 維持的踏板 —— 批判 A5 的修正）。
- CI 不碰 MPK 也不碰延遲 Docker —— 那些留在 Maintainer 的機器上（08）。
