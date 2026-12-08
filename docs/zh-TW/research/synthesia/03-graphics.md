> **語言：** [Français](../../../fr/research/synthesia/03-graphics.md) · [Português (BR)](../../../pt-BR/research/synthesia/03-graphics.md) · [English (US)](../../../en-US/research/synthesia/03-graphics.md) · **繁體中文**

# RECON 008 —— Synthesia 10.9 的圖形渲染

來源：Synthesia.exe 的靜態匯入（ev_57d087cb47a85efa441274250a6be36b629d8442f0d2448dedc8a5c9f37ba7b2）、
總覽/區段（ev_ff9d16f81b356eda7e65c91e47edc8d35cb1fca5bfb56b1ba60d6859d22b45dd）、本地字串、
readme.html + synthesiagame.com。

## 圖形堆疊（由匯入確認）

- **OpenGL（經 WGL）**：`OPENGL32.dll` —— `wglCreateContext`、`wglMakeCurrent`、`wglGetProcAddress`、
  `wglDeleteContext`（傳統 GL context，無靜態 GL 綁定）。存在字串 `wglSwap` ——
  交換緩衝函式（例如 `wglSwapLayerBuffers`）的執行期解析。
- **GDI32.dll** —— 顯示/DC 操作（視窗/bitmap）。
- **gdiplus.dll** —— GDI+ 2D：`GdipDrawString`、`GdipMeasureString`、`GdipCreatePath`/`DrawPath`/`FillPath`、
  `GdipSetSmoothingMode`、矩陣（`GdipCreateMatrix`/`ScaleMatrix`/`SetWorldTransform`）、
  bitmaps（`BitmapLockBits`/`UnlockBits`）、字型（`CreateFontFromLogfontW`、`GetEmHeight`、
  `GetCellAscent`、`StringFormat`）、pen/brush/solidfill。
- **USER32**：視窗（`CreateWindowExW`、`RegisterClassW`）、DPI（`SetProcessDPIAware`）、觸控
  （`RegisterTouchWindow`/`GetTouchInputInfo`/`CloseTouchInputHandle`）、鍵盤
  （`GetKeyState`/`GetKeyboardState`/`ToUnicode`/`MapVirtualKeyW`）、剪貼簿、`SendInput`。

## 區段與資源

- `.rsrc` = 14,675,968 位元組（二進位 20 MB 中的約 14 MB）—— 可執行檔的大部分是資源
  （ev_ff9d16f8…）。型別清單在
  ev_46effdf0a8cc0eb1e4f0b88b8ce21a702a3613ae35ef385963d38f2b9184407f（型別/計數；依限制**未**擷取內容）。
- 與資源匯入一致：`FindResourceW`、`LoadResource`、`SizeofResource`、`LockResource`（KERNEL32）——
  執行期資源載入。

## 音符與鍵盤的視覺呈現

- **已確認（間接）**：Synthesia.exe 中的字串 `FallingNotes` —— 落下音符元件；
  readme/網站：「falling notes」、可開關的「sheet music」、帶「下一音符」標記的標籤（labels）。
- 未映射：繪製管線（哪一層使用 GL 或 GDI+）、場景、shader（若有的話）、鍵盤幾何、渲染快取。
  需要反編譯 —— 不在本階段範圍。GDI+ 用於文字與量測，暗示 GDI+ 處理 UI/標籤/樂譜，
  而 GL 處理遊戲場景 —— **假說**（無證據支持）。

## 圖形更新與音樂同步

- `wglSwap`（交換緩衝）+ 時鐘原語（QPC —— 見 [04-timing.md](04-timing.md)）支持渲染迴圈
  對音訊同步，**但**兩者之間的連結無法靜態觀察。
- 公開證據（10.9 變更日誌）：「Major label performance improvement (for better battery life and
  fewer stutters)」—— 顯示標籤的渲染成本是已知瓶頸。
