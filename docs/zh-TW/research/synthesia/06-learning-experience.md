> **語言：** [Français](../../../fr/research/synthesia/06-learning-experience.md) · [Português (BR)](../../../pt-BR/research/synthesia/06-learning-experience.md) · [English (US)](../../../en-US/research/synthesia/06-learning-experience.md) · **繁體中文**

# RECON 008 —— Synthesia 的學習體驗（公開文件）

主要來源：synthesiagame.com（官方網站）與目錄中的 readme.html（`_ref\Synthesia\readme.html`，
Synthesia 10.9）。二進位僅在元件名稱（字串）上被查閱，未擷取任何資源。

## 已分析的版本

- **Synthesia 10.9**（readme.html 與網站一致；2022 年 12 月的 10.9）。8/8 指紋由 Session Assistant 驗證（RECON 002×004）。

## 練習模式（官方網站）

- **Melody Practice**：「Synthesia waits for you to play the correct note before moving on」
  —— 由學習者的輸入驅動的播放。
- **Practice Hands Separately**：選擇要練的手；Synthesia 演奏其餘部分。
- **Recital**：出現在 readme 與二進位字串中 —— 演奏會模式（本輪未從網站取得詳細描述）。
- **Free Play**（10.9 的重大新功能）：和弦調號、更完整的錄音、多個輸入樂器、含更多設定的齒輪選單
  （例如風格音量）。
- **Sheet music**：可開關的樂譜；10.8 重做了全螢幕導航。
- **Labels**：鍵盤/通道上的音符標籤，附動畫「下一音符」標記（10.9）。

## 辨識與評分

- 「Immediate feedback shows how you played. Long term tracking shows how you're improving」
  （網站）—— 即時回饋 + 長期追蹤。
- **Finger Number Hints**：「Remind yourself which finger is best using a simple one-click gesture」
  —— 指法建議。
- 二進位中的字串：`Practice`、`Notebook`、`Recital`、`Melody` —— 一致的元件/模式名稱
  （內部語義未驗證）。

## 學習追蹤

- Notebook（字串 `Notebook`）—— 元件名稱；長期進度功能在本輪僅由網站籠統文件化。

## 硬體與媒體支援

- **Lighted Keyboard**：「See upcoming notes in melody practice right on your lighted keyboard」
  —— 供發光鍵盤的音符預覽輸出（經 MIDI out；機制在本階段**無法**靜態觀察）。
- 內容：收錄 150 首曲目、Music Store（MIDI/附加品）、任意 MIDI 檔案；
  自 10.8 起可載入 **MusicXML**（依變更日誌，額外的音樂資訊尚未用於繪製樂譜）。
- 商業解鎖：「Unlock for $39 $29」（公開產品資訊；啟用機制**依限制排除**於調查之外）。

## 二進位 ↔ 文件交叉確認

- 二進位中存在 `FallingNotes`、`Melody`、`Recital`、`Practice`、`Notebook` —— 與公開文件的
  詞彙一致。每個元件的內部用法：**未**驗證。

## 限制

- 本輪未收集詳細的說明/支援頁面（預算）；檔案依賴首頁與 readme 的變更日誌。
- 未擷取任何二進位資源；此處不含任何專有內容的複製。
