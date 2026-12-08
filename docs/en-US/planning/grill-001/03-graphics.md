> **Language:** [Français](../../../fr/planning/grill-001/03-graphics.md) · [Português (BR)](../../../pt-BR/planning/grill-001/03-graphics.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-001/03-graphics.md)

# GRILL 001 — Graphics Engineer (proposals + post-critique revision)

Status: proposal (not a decision). Evidence: docs 03, 04, 05, 08, 00.

## Proposals
1. **Layered pipeline** (back→front): background/lane → falling notes → keyboard → labels/feedback → UI. Two rendering families: game scene (notes/keyboard — rectangles) and text/2D (labels, sheet music) — mirrors Synthesia's GL (scene) + GDI+ (text) split (C8).
2. **Temporal culling + batching**: only emit notes in window `t ∈ [now, now+window]`; 1 instanced quad per note (color/position per attribute) — 1 draw call for notes + 1 for the keyboard.
3. **Temporal→spatial**: pixels per second (configurable; pixels/beat alternative is our hypothesis — Synthesia showed no evidence for its criterion). `y = (t_note − t_now) × px/s`.
4. **Frame**: 60 fps target (budget ≤16.6 ms); extension-conditional VSync (Synthesia pattern — doc 08/C14) with timer fallback; delta-time from monotonic clock.
5. **Rendering candidates** (criteria for the Maintainer to eliminate and choose): wgpu (portable, complex), SDL2 2D (simple, limited batching), egui (fast UI, custom scene), WebView (accessibility/text, latency risk). *(DA critique: a list without elimination = procrastination — see 06.)*
6. **DPR/accessibility**: logical coordinates → pixels; Synthesia's `SetProcessDPIAware` (doc 03) confirms DPI awareness is mandatory; high contrast, configurable labels.

## Visual ↔ Musical Synchronization (REVISED after critique — T2)
- **Source of truth = monotonic clock (QPC-style)**; audio stream position **gently corrects, does not drive**. Graphics' formulation is the only one consistent with RECON 009 evidence: C15 proves the shared QPC clock; the UI↔BASS-position link is gap 3 of doc 07 (NOT observed). Perf Eng's claim that "audio is the source of truth" has no binary evidence and was downgraded to a hypothesis.
- Frame: `t_music = clock.now()` → culling → positions; audio thread never blocks rendering (SRW/atomics, doc 05).
- **Melody practice**: pausable clock (freezes `t_music` waiting for the right note — official site).

## Lessons from Synthesia (public evidence)
- Per-frame labels were a bottleneck (10.9: "major label performance improvement") → rasterized text cache, content-based invalidation.
- Song list was 100x too slow (10.8) → catalog/I-O outside the per-frame path, lazy/async loading.

## Risks
- Two rendering stacks (GL-like + text) duplicate code; pure wgpu requires its own text atlas.
- VSync unavailable on some drivers → timer path mandatory (Synthesia explicitly codes it).
- Audio driving without smooth correction → notes "pulse" (jitter).

## Questions for the Maintainer
1. v1 platforms: Windows-only or cross-platform (decides wgpu vs SDL2)?
2. Labels/sheet music in MVP or phase 2?
3. Custom renderer (wgpu) or glue layer (egui/SDL2) — complexity appetite?
