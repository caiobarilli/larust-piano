> **語言：** [Français](../../../fr/planning/grill-001/03-graphics.md) · [Português (BR)](../../../pt-BR/planning/grill-001/03-graphics.md) · [English (US)](../../../en-US/planning/grill-001/03-graphics.md) · **繁體中文**

# GRILL 001 — Graphics Engineer（提案 + 批判後修訂）

狀態：提案（非決策）。證據：docs 03、04、05、08、00。

## 提案
1. **分層管線**（後→前）：背景/音軌 → 落下音符 → 鍵盤 → 標籤/視覺回饋 → UI。兩類渲染：遊戲場景（音符/鍵盤——矩形）與文字/2D（標籤、樂譜）——呼應 Synthesia 的 GL（場景）+ GDI+（文字）（C8）。
2. **時間剔除 + 批次**：只發出 `t ∈ [now, now+視窗]` 內的音符；每個音符 1 個實例化 quad（以屬性控制顏色/位置）——音符 1 次 draw call + 鍵盤 1 次。
3. **時間→空間**：像素/秒（可設定；像素/拍是我們的假說——Synthesia 未凸顯此準則）。`y = (t_note − t_now) × px/s`。
4. **Frame**：目標 60 fps（預算 ≤ 16.6 ms）；VSync 在延伸上條件式（Synthesia 模式——doc 08/C14），備援為計時器；delta-time 來自單調時鐘。
5. **渲染候選**（供 Maintainer 淘汰與選擇的準則）：wgpu（可攜、複雜）、SDL2 2D（簡單、批次有限）、egui（UI 快速、自訂場景）、WebView（無障礙/文字、延遲風險）。*（DA 批判：未淘汰的清單 = 拖延——見 06。）*
6. **DPR/無障礙**：邏輯座標 → 像素；Synthesia 的 `SetProcessDPIAware`（doc 03）確認 DPI 為必要；高對比、可設定的標籤。

## 視覺 ↔ 音樂同步（批判後修訂 —— T2）
- **真值來源 = 單調時鐘（QPC 型）**；音訊串流位置**平滑校正，不下指令**。Graphics 的表述是唯一與 RECON 009 證據相容的：C15 證明共用 QPC 時鐘；UI↔BASS 位置的連結是 doc 07 的缺口 3（未觀察）。Perf Eng「音訊是真值來源」的主張在二進位中無任何證據，已被降級為假說。
- Frame：`t_music = clock.now()` → 剔除 → 位置；音訊執行緒永不阻塞渲染（SRW/atomics，doc 05）。
- **Melody practice**：可暫停的時鐘（等待正確音符時凍結 `t_music`——官方網站）。

## Synthesia 教訓（公開證據）
- 每影格重算的標籤曾是瓶頸（10.9：「major label performance improvement」）→ 點陣化文字快取、依內容失效。
- 曲目清單慢了 100 倍（10.8）→ 目錄/IO 移出每影格路徑，lazy/非同步載入。

## 風險
- 兩套渲染堆疊（GL 型 + 文字）複製程式碼；純 wgpu 需要自己的文字圖集。
- 某些驅動程式無 VSync → 必須有計時器路徑（Synthesia 明確實作了它）。
- 音訊下指令而無平滑校正 → 音符「脈動」（抖動）。

## 給 Maintainer 的問題
1. v1 平台：僅 Windows 還是多平台（決定 wgpu vs SDL2）？
2. MVP 內含標籤/樂譜，還是第 2 階段？
3. 自研渲染引擎（wgpu）或組裝層（egui/SDL2）——對複雜度的容忍度？
