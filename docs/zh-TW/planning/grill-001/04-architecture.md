> **語言：** [Français](../../../fr/planning/grill-001/04-architecture.md) · [Português (BR)](../../../pt-BR/planning/grill-001/04-architecture.md) · [English (US)](../../../en-US/planning/grill-001/04-architecture.md) · **繁體中文**

# GRILL 001 — Software Architect（提案 + 批判後修訂）

狀態：提案（非決策）。核心堆疊 Laravel+Rust 由 Maintainer 固定（未受質疑）。證據：docs 07、00、01、02、08。

## 1. Laravel ↔ Rust 模組化

| 職責 | 端 | 依據 |
|---|---|---|
| 曲目目錄（MIDI/MusicXML 匯入、metadata、搜尋） | Laravel | CRUD、儲存；教訓 10.8（歌曲清單 100 倍慢） |
| 設定檔、進度、統計（C16 的 `stat*`） | Laravel | 持久化 + Web 畫面 |
| 練習會話 | Laravel | 歷史記錄 |
| 即時：時鐘、MIDI、合成、逐音符評分、渲染 | Rust | 延遲/確定性（C9/C15；事件驅動合成 doc 02） |

**邊界（準則，非最終選擇）**：FFI 被排除，因為它耦合崩潰領域（合成可能拖垮 Web 伺服器）；事件串流採 named pipes/二進位；v1 中 gRPC 過重。裁定準則：延遲+背壓 → pipe；CRUD → Laravel 的 HTTP。*（批判 T8：若遊戲 UI 是 Web，「精簡指令的 Rust facade」就成為真正的協定——需要文件化或採用正式 RPC；阻塞主要邊界。）*

**「Rust facade」**：少量指令（`init`、`load_song`、`start`、`stop`、`event_in`、`state_out`）——呼應 Synthesia 的窄契約（按符號 `GetProcAddress`，C13）。

## 2. 事件生命週期 → 模組（重建的契約，無程式碼）
1. `midi-input`（Rust）：探索 + callbacks → 單一 `MidiEvent`；trait `MidiBackend`。
2. `sequencer`（Rust）：音軌/標記 → 按 tick 排程；**可注入的 trait Clock**（Synthesia 的時鐘推導仍是公開缺口——doc 07 缺口 3；我們的版本：QPC 單調下指令、串流位置校正——批判 T2 的決策，由 C15 支持）。
3. `synth-out`（Rust）：事件 → 合成引擎（BASSMIDI vs Rust SF2 函式庫 = 未決，授權）。
4. `evaluator`（Rust）：預期×實際 → 以樂句結尾聚合的事實（非逐音符）。
5. `progress`（Laravel）：消費事實、持久化、呈現。

## 3. 可測試性
- 可注入時鐘（trait Clock）；MIDI loopback/腳本化（Synthesia 未暴露——我們應該做）；離屏渲染引擎（第一天就抽象化 surface）；headless 合成器含優雅降級（C13）；evaluator 以固定 MIDI 案例對應預期事實。

## 4. 可攜性（現在就準備）
在以下之處使用 trait：裝置探索（`DeviceEnumerator`——SetupDi/CM_* 屬 C7）、MIDI backends、音訊輸出、Clock、渲染 surface。GDI+/WGL 保持在 backend 內，永不進入領域層。

## 5. v1 的複雜度裁剪（反 Synthesia）
1 個 MIDI backend + loopback（不是 3 個）；合成器 fail-fast（C13 後段的 gating 屬第 2 階段）；1 個內建 SF2（無 `FontInitUser`）；無藍牙（排除 `is_bluetooth`）；無網路/store（排除 H2/H3）；3–4 個 profile 指標（節奏、旋律、總分）——C16 照亮 schema，而非 UI。

## 風險
- PHP↔Rust 音樂模型重複可能分歧 → 單一版本化契約，由 Rust 產生。
- 過早選錯邊界 = 重寫 → 先做實測延遲的 pipe PoC 再凍結。
- 合成引擎授權未定（BASS 付費；oxisynth 的 LGPL 衍生未驗證——批判 T5）。

## 給 Maintainer 的問題
1. 遊戲 UI：原生視窗（Rust）或 Web？——阻塞主要邊界。
2. 合成引擎：BASS（授權）或 SF2 函式庫（先驗證 oxisynth 的授權）？
3. 在決定 IPC 之前先做實測延遲的 pipe PoC？
4. v1：多少個強制的 profile 指標？
