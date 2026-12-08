> **Language:** [Français](../../../fr/planning/grill-002/09-maintainer-approval.md) · [Português (BR)](../../../pt-BR/planning/grill-002/09-maintainer-approval.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-002/09-maintainer-approval.md)

# GRILL 002 — Pending Maintainer Approvals

Nothing below is approved. Mark ✔/✘ or answer in the XXX slots.

## Implementation Blockers
| # | Decision | Panel Recommendation | Your Approval |
|---|---|---|---|
| A1 | D1: non-commercial portfolio NOW; BASS vetoed STRATEGICALLY (not legally) | Yes/No | XXX |
| A2 | D2: game in a NATIVE Rust window (egui/eframe); Laravel for web platform only | Yes/No | XXX |
| A3 | D3: FluidSynth 2.4.8 via DLL (LGPL, dynamic linking) as v1 engine; oxisynth = experiment gated on T5; TinySoundFont eliminated | Yes/No | XXX |
| A4 | D4: midir (WinMM) in v1 | Yes/No | XXX |
| A5 | D5: latency on bare metal only; Docker for throughput/memory only | Yes/No | XXX |
| A6 | D6: Windows-only v1; mobile hypothesis frozen until midir-Android is verified | Yes/No | XXX |

## v1 Scoping
| # | Decision | Recommendation | Approval |
|---|---|---|---|
| A7 | D7: labels in v1; sheet music in phase 2 | Yes/No | XXX |
| A8 | D8: lighted keyboard in phase 2 (on-screen highlight in v1) | Yes/No | XXX |
| A9 | D9: 1 bundled SF2 (+verify SF2 license); user soundfonts in phase 2 | Yes/No | XXX |
| A10 | D11: 3 metrics (rhythm, melody, total) | Yes/No | XXX |
| A11 | D12: pipe canceled; contract = 2 HTTP JSON endpoints | Yes/No | XXX |
| A12 | D13: timeBeginPeriod default ON, A/B before discarding | Yes/No | XXX |

## Personal/Strategic Information (XXX — only you can answer)
| # | Question | Why It Matters |
|---|---|---|
| XXX-1 | D14: development laptop hardware (CPU/RAM/audio)? | Calibration of D10 hypotheses |
| XXX-2 | Real intent to commercialize within the project horizon? | If yes, reopen license review (BASS pricing, LGPL and commercial use) |
| XXX-3 | Offline progress in v1: append-only queue + sync (recommended) or online-only (even simpler)? | Persistence (X5/X6) |
| XXX-4 | Profile authentication in Laravel (accounts?) or anonymous local profiles? | Security/scope for M5 |
| XXX-5 | Preferred hosted CI provider? | Pipeline (07) |
| XXX-6 | Do you accept using the FluidR3_GM soundfont after license verification, or prefer another SF2? | D9 |
| XXX-7 | Can milestone M2 depend on you for physical testing (schedule/participation)? | Bench A |

## Suggested Resolution Order
A1 → A2 → A3 (with T5 verification if oxisynth is preferred) → A4–A6 → scoping → XXX-1..7. Once A1–A6 are approved, M0 can begin in a new round (EXEC).
— OpenCode — GLM-5.3 Flash
