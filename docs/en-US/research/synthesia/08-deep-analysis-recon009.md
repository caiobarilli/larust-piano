> **Language:** [Français](../../../fr/research/synthesia/08-deep-analysis-recon009.md) · [Português (BR)](../../../pt-BR/research/synthesia/08-deep-analysis-recon009.md) · **English (US)** · [繁體中文](../../../zh-TW/research/synthesia/08-deep-analysis-recon009.md)

# RECON 009 — Deep Analysis (Ghidra 12.2, Targeted Conceptual Decompilation)

Ephemeral Ghidra session on `Synthesia.exe` (SHA-256 7fbfa73d…361f). Round restriction:
CONCEPTUAL understanding of mechanisms — no decompiled code is reproduced in this document
and no algorithms are transcribed; only behavioral descriptions and named facts.

## Audio Engine — FUN_140333e70 (MidiComm_bass.cpp)

5,074 B procedure (0x140333e70–0x140335241), 1,070 instructions, 36 blocks, 31 referenced
strings (ev_2938dcaf… dossier; ev facets cited below). Findings:

- **Identity**: references to build path `C:\TeamCityAgent\work\…\src\Synthesia\midi\MidiComm_bass.cpp`
  — Synthesia's BASS module is named `MidiComm_bass` (consistent with the MidiComm* classes).
- **Load sequence** (evidenced by string references at body addresses):
  `LoadLibraryW("bass.dll")` → per-symbol `GetProcAddress` → `LoadLibraryW("bassmidi.dll")` →
  same → `BASS_MIDI_GetVersion` queried multiple times.
- **Graceful degradation**: strings "Unable to load bass.dll, built-in synth will be unavailable.",
  "Unable to load bassmidi.dll, built-in synth will be unavailable.", "Unable to find '<X>' in
  bass[.dll|midi.dll], built-in synth will be unavailable.", ".  Disabling built-in synth."
  → the BASSMIDI synth is the "built-in synth", and the app runs without it if loading fails.
- **Version gating**: "Unexpected BASS version.  We want <X>" (BASS), "BASSMIDI <=2.4.14"
  (rejects BASSMIDI ≤ 2.4.14 — requires > 2.4.14; exact target text is in the binary, cited as
  evidence rather than our own specification). "Found <version>" on success.
- **External callees**: LoadLibraryW, GetProcAddress, FreeLibrary (KERNEL32) + ~26 internal functions.
  Callers: 0x14011d7a0, 0x1402d4880, 0x140336070 (app initialization path — not
  deeply analyzed in this round).
- H4 (registration via BASSplugin/PluginLoad): remains a likely mechanism; the MidiComm_bass
  loader uses explicit per-symbol GetProcAddress (flexible-load BASS host pattern).
  Confirmation of plugin registration was not observed in this round.

## Graphics Pipeline — VSync: FUN_1401277f0 (ev_fb03866d…, dossier ev_9d964284…)

- 38 instructions, 8 blocks. `wglGetProcAddress` (OPENGL32) resolver for
  `wglGetExtensionsStringEXT` → checks the `WGL_EXT_swap_control` extension → if present, obtains
  `wglSwapIntervalEXT` and stores the pointers in global data (DAT_140519d50/58).
- Initialization protected by a C++ thread-safe guard (`_Init_thread_header/_footer`).
- 3 callers. Meaning: WGL context VSync is configured dynamically and only when the extension
  exists; the effective runtime interval is NOT statically observable.

## Timing Engine — QueryPerformanceCounter Usage (xrefs ev via `xrefs`)

- QPC IAT import (EXTERNAL:0x93) has 5 references: 3 code sites
  (0x140068cb3, 0x14038f369, 0x1403940c2), 1 string label (0x1403c90b9), 1 IAT.
- FUN_140068c80 (196 B): QPC/QPF wrapper (0 direct callers, 9 incoming references —
  likely indirect/virtual usage). FUN_14039406c (172 B) and FUN_14038f360 (25 B): direct uses.
- win10-midi.dll also imports QPC (RECON 008) — the high-resolution clock is shared
  between audio and MIDI.
- Still UNOBSERVED: where musical time is derived (BASS channel position vs. pure QPC).

## Learning Engine — Statistics Screen: FUN_140325fe0 (ev_86acae76…)

- 2,889 B, 629 instructions, 39 blocks, 27 referenced strings. UI/state strings:
  `statRhythm`, `statMelody`, `statTotalSongs`, `statFirstSong`, `statNotesHeld`,
  `statTotalNotes`, `statRecital`, `profileDetailsScreen`, `anonymousUser`, `calculating`,
  `table`, `titleText`, `footer`, `backButton`, `deleteButton`.
- **Interpretation (naming evidence, not algorithm)**: Synthesia maintains per-profile
  statistics across categories — rhythm, melody, total songs, first song (date),
  held notes (sustain/held), total notes, recital.
- "Notebook" does not appear in Ghidra defined strings (UTF-16 or packed — gap; the local ASCII
  scan in RECON 008 found `Notebook`, possibly UTF-8/intact definition in another block).
- Evaluation criteria and errors: NOT verified in this round (played-vs-expected comparison
  function not located; would require additional search beyond budget).

## Concurrency — Targeted Observations

- Thread-safe init guards present even in small modules (VSync) — consistent pattern of
  guarded static initialization (C++ `_Init_thread_*`).
- The BASS loader centralizes load/unload (FreeLibrary in a callee) — clean shutdown.
- No new threading data beyond RECON 008 in this round.

## Budget and Honesty

- MCP calls: ~74 (limit of 60 EXCEEDED — cost came from probing view/facet schemas
  and analyze_function + get_evidence_bundle chains). Time: ~50 min of 60.
- Ghidra session opened once and closed with close_binary (clean teardown).
- Decompilation used solely for conceptual reading; nothing copied or reproduced.
