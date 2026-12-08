> **Language:** [Français](../../../fr/research/synthesia/03-graphics.md) · [Português (BR)](../../../pt-BR/research/synthesia/03-graphics.md) · **English (US)** · [繁體中文](../../../zh-TW/research/synthesia/03-graphics.md)

# RECON 008 — Synthesia 10.9 Graphics Rendering

Sources: static imports of Synthesia.exe (ev_57d087cb47a85efa441274250a6be36b629d8442f0d2448dedc8a5c9f37ba7b2),
overview/sections (ev_ff9d16f81b356eda7e65c91e47edc8d35cb1fca5bfb56b1ba60d6859d22b45dd), local strings,
readme.html + synthesiagame.com.

## Graphics Stack (CONFIRMED by imports)

- **OpenGL (via WGL)**: `OPENGL32.dll` — `wglCreateContext`, `wglMakeCurrent`, `wglGetProcAddress`,
  `wglDeleteContext` (traditional GL context, no static GL bindings). String `wglSwap`
  present — runtime resolution of a buffer-swap function (e.g., `wglSwapLayerBuffers`).
- **GDI32.dll** — display/DC operations (window/bitmap).
- **gdiplus.dll** — 2D GDI+: `GdipDrawString`, `GdipMeasureString`, `GdipCreatePath`/`DrawPath`/
  `FillPath`, `GdipSetSmoothingMode`, matrices (`GdipCreateMatrix`/`ScaleMatrix`/`SetWorldTransform`),
  bitmaps (`BitmapLockBits`/`UnlockBits`), fonts (`CreateFontFromLogfontW`, `GetEmHeight`,
  `GetCellAscent`, `StringFormat`), pen/brush/solidfill.
- **USER32**: windowing (`CreateWindowExW`, `RegisterClassW`), DPI (`SetProcessDPIAware`), touch
  (`RegisterTouchWindow`/`GetTouchInputInfo`/`CloseTouchInputHandle`), keyboard
  (`GetKeyState`/`GetKeyboardState`/`ToUnicode`/`MapVirtualKeyW`), clipboard, `SendInput`.

## Sections and Resources

- `.rsrc` = 14,675,968 B (~14 MB out of the 20 MB binary) — most of the executable consists of
  resources (ev_ff9d16f8…). Type inventory in ev_46effdf0a8cc0eb1e4f0b88b8ce21a702a3613ae35ef385963d38f2b9184407f
  (types/counts; CONTENTS not extracted, by restriction).
- Consistent with resource imports: `FindResourceW`, `LoadResource`, `SizeofResource`, `LockResource`
  (KERNEL32) — runtime resource loading.

## Visual Representation of Notes and Keyboard

- **CONFIRMED (indirect)**: string `FallingNotes` in Synthesia.exe — falling-notes component;
  readme/website: "falling notes", toggleable "sheet music", labels with an upcoming-note
  ("next note") marker.
- UNMAPPED: drawing pipeline (which layer uses GL vs. GDI+), scene, shaders (if any),
  keyboard geometry, render cache. Requires decompilation — out of scope for this phase.
  Using GDI+ for text/measurement suggests GDI+ handles UI/labels/sheet music while GL handles the
  gameplay scene — HYPOTHESIS (not evidenced).

## Graphics Updates and Musical Synchronization

- `wglSwap` (buffer swap) + clock primitives (QPC — see [04-timing.md](04-timing.md)) support the
  render loop vs. audio sync, BUT the link between them is not statically observable.
- Public evidence (10.9 changelog): "Major label performance improvement (for better battery
  life and fewer stutters)" — indicates that label rendering cost was a known bottleneck.
