> **Idioma:** [Français](../../../fr/research/synthesia/03-graphics.md) · **Português (BR)** · [English (US)](../../../en-US/research/synthesia/03-graphics.md) · [繁體中文](../../../zh-TW/research/synthesia/03-graphics.md)

# RECON 008 — Renderização gráfica do Synthesia 10.9

Fontes: import estático do Synthesia.exe (ev_57d087cb47a85efa441274250a6be36b629d8442f0d2448dedc8a5c9f37ba7b2),
overview/seções (ev_ff9d16f81b356eda7e65c91e47edc8d35cb1fca5bfb56b1ba60d6859d22b45dd), strings locais,
readme.html + synthesiagame.com.

## Stack gráfico (CONFIRMADO por imports)

- **OpenGL (via WGL)**: `OPENGL32.dll` — `wglCreateContext`, `wglMakeCurrent`, `wglGetProcAddress`,
  `wglDeleteContext` (contexto GL tradicional, não bindings estáticos de GL). String `wglSwap`
  presente — resolução em runtime de função de troca de buffers (ex.: `wglSwapLayerBuffers`).
- **GDI32.dll** — operações de display/DC (janela/bitmap).
- **gdiplus.dll** — GDI+ 2D: `GdipDrawString`, `GdipMeasureString`, `GdipCreatePath`/`DrawPath`/
  `FillPath`, `GdipSetSmoothingMode`, matrizes (`GdipCreateMatrix`/`ScaleMatrix`/`SetWorldTransform`),
  bitmaps (`BitmapLockBits`/`UnlockBits`), fontes (`CreateFontFromLogfontW`, `GetEmHeight`,
  `GetCellAscent`, `StringFormat`), pen/brush/solidfill.
- **USER32**: janela (`CreateWindowExW`, `RegisterClassW`), DPI (`SetProcessDPIAware`), toque
  (`RegisterTouchWindow`/`GetTouchInputInfo`/`CloseTouchInputHandle`), teclado
  (`GetKeyState`/`GetKeyboardState`/`ToUnicode`/`MapVirtualKeyW`), clipboard, `SendInput`.

## Seções e recursos

- `.rsrc` = 14.675.968 B (~14 MB de 20 MB do binário) — a maior parte do executável é recurso
  (ev_ff9d16f8…). Inventário de tipos em ev_46effdf0a8cc0eb1e4f0b88b8ce21a702a3613ae35ef385963d38f2b9184407f
  (tipos/contagens; CONTEÚDO não extraído, por restrição).
- Coerente com imports de recursos: `FindResourceW`, `LoadResource`, `SizeofResource`, `LockResource`
  (KERNEL32) — carregamento de recursos em runtime.

## Representação visual de notas e teclado

- **CONFIRMADO (indireto)**: string `FallingNotes` no Synthesia.exe — componente de notas em queda;
  readme/site: "falling notes", "sheet music" alternável, rótulos (labels) com marcador de
  "próxima nota".
- NÃO MAPEADO: pipeline de desenho (qual camada usa GL vs GDI+), cena, shaders (se houver),
  geometria do teclado, cache de render. Exige descompilação — fora do escopo desta fase.
  O uso de GDI+ para texto/medida sugere que GDI+ atende UI/labels/partitura e o GL atende a
  cena de jogo — HIPÓTESE (não evidenciada).

## Atualização gráfica e sincronização musical

- `wglSwap` (troca de buffers) + primitivas de clock (QPC — ver 04-timing.md) sustentam loop de
  render vs sincronia de áudio, MAS a ligação entre ambos não é observável estaticamente.
- Evidência pública (changelog 10.9): "Major label performance improvement (for better battery
  life and fewer stutters)" — indica que o custo de renderização de labels era gargalo conhecido.
