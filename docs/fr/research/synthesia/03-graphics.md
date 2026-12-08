> **Langue :** **Français** · [Português (BR)](../../../pt-BR/research/synthesia/03-graphics.md) · [English (US)](../../../en-US/research/synthesia/03-graphics.md) · [繁體中文](../../../zh-TW/research/synthesia/03-graphics.md)

# RECON 008 — Rendu graphique de Synthesia 10.9

Sources : imports statiques de Synthesia.exe (ev_57d087cb47a85efa441274250a6be36b629d8442f0d2448dedc8a5c9f37ba7b2),
vue d'ensemble/sections (ev_ff9d16f81b356eda7e65c91e47edc8d35cb1fca5bfb56b1ba60d6859d22b45dd), chaînes locales,
readme.html + synthesiagame.com.

## Pile graphique (CONFIRMÉE par les imports)

- **OpenGL (via WGL)** : `OPENGL32.dll` — `wglCreateContext`, `wglMakeCurrent`, `wglGetProcAddress`,
  `wglDeleteContext` (contexte GL traditionnel, pas de liaisons GL statiques). Chaîne `wglSwap`
  présente — résolution à l'exécution d'une fonction d'échange de tampons (ex. `wglSwapLayerBuffers`).
- **GDI32.dll** — opérations d'affichage/DC (fenêtre/bitmap).
- **gdiplus.dll** — GDI+ 2D : `GdipDrawString`, `GdipMeasureString`, `GdipCreatePath`/`DrawPath`/
  `FillPath`, `GdipSetSmoothingMode`, matrices (`GdipCreateMatrix`/`ScaleMatrix`/`SetWorldTransform`),
  bitmaps (`BitmapLockBits`/`UnlockBits`), polices (`CreateFontFromLogfontW`, `GetEmHeight`,
  `GetCellAscent`, `StringFormat`), pen/brush/solidfill.
- **USER32** : fenêtre (`CreateWindowExW`, `RegisterClassW`), DPI (`SetProcessDPIAware`), tactile
  (`RegisterTouchWindow`/`GetTouchInputInfo`/`CloseTouchInputHandle`), clavier
  (`GetKeyState`/`GetKeyboardState`/`ToUnicode`/`MapVirtualKeyW`), presse-papiers, `SendInput`.

## Sections et ressources

- `.rsrc` = 14 675 968 o (~14 Mo sur les 20 Mo du binaire) — la majeure partie de l'exécutable est constituée
  de ressources (ev_ff9d16f8…). Inventaire des types dans
  ev_46effdf0a8cc0eb1e4f0b88b8ce21a702a3613ae35ef385963d38f2b9184407f (types/comptages ; CONTENU non extrait,
  par restriction).
- Cohérent avec les imports de ressources : `FindResourceW`, `LoadResource`, `SizeofResource`, `LockResource`
  (KERNEL32) — chargement de ressources à l'exécution.

## Représentation visuelle des notes et du clavier

- **CONFIRMÉ (indirect)** : chaîne `FallingNotes` dans Synthesia.exe — composant de notes qui tombent ;
  readme/site : « falling notes », « sheet music » activable/désactivable, étiquettes (labels) avec marqueur
  de « note suivante ».
- NON CARTOGRAPHIÉ : pipeline de dessin (quelle couche utilise GL ou GDI+), scène, shaders (le cas échéant),
  géométrie du clavier, cache de rendu. Exige une décompilation — hors périmètre de cette phase.
  L'usage de GDI+ pour le texte et la mesure suggère que GDI+ gère l'interface/les étiquettes/la partition et
  que GL gère la scène de jeu — HYPOTHÈSE (non étayée par une preuve).

## Mise à jour graphique et synchronisation musicale

- `wglSwap` (échange de tampons) + primitives d'horloge (QPC — voir [04-timing.md](04-timing.md)) soutiennent
  la boucle de rendu vis-à-vis de la synchronisation audio, MAIS le lien entre les deux n'est pas observable
  statiquement.
- Preuve publique (journal des modifications 10.9) : « Major label performance improvement (for better battery
  life and fewer stutters) » — indique que le coût de rendu des étiquettes était un goulot d'étranglement connu.
