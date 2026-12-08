> **Language:** [Français](../../../fr/planning/grill-002/04-risk-register.md) · [Português (BR)](../../../pt-BR/planning/grill-002/04-risk-register.md) · **English (US)** · [繁體中文](../../../zh-TW/planning/grill-002/04-risk-register.md)

# GRILL 002 — Risk Register

| ID | Risk | Prob. | Impact | Proposed Mitigation | Owner |
|---|---|---|---|---|---|
| R1 | **T5 (oxisynth LGPL/derivation)** poorly resolved forces an engine swap mid-roadmap | Medium | High | `trait SynthEngine` + decision BEFORE M2; oxisynth strictly as an experiment | Maintainer |
| R2 | FluidSynth-DLL: DLL distribution + LGPL obligations overlooked | Medium | Medium | Compliance checklist (credit LGPL, allow replacement, ship DLL) in the release pipeline | Architect |
| R3 | License of bundled SF2 (FluidR3_GM) unverified | Low | High | Verify BEFORE bundling (D9); fallback: another SF2 with a documented license | Maintainer |
| R4 | egui cannot sustain a dense scene (unmeasured hypothesis) | Medium | Medium | Renderer elimination criteria WRITTEN before M3; `rp-render` as data allows swapping the painting layer | Graphics |
| R5 | midir-Android unviable → future mobile compromised | Unknown | Low (v1) | 1-afternoon check before citing mobile in any decision (D6) | Architect |
| R6 | Real MPK + WinMM driver latency > hypotheses (D10) | Medium | Medium | Calibrate in M0 first; configurable buffer; exclusive WASAPI as fallback | Perf |
| R7 | timeBeginPeriod needed and forgotten → perceptible jitter | Medium | Medium | Paired A/B (D13) in M0; default ON until measured | Perf |
| R8 | Offline queue diverges from Laravel | Low | Medium | Append-only without merge; dedup by session_id; sync only when online | Architect |
| R9 | Scope creep (sheet music, lighted keyboard, user soundfonts, networking) | High | Medium | Roadmap with epics explicitly marked phase-2 (08) | Maintainer |
| R10 | FluidSynth on Windows: right version build/DLL | Medium | Medium | Use official builds; pin version 2.4.8 in release; pipeline validates DLL presence | Infra |
| R11 | BASS reconsidered without pricing due diligence | Low | Low | Only if D1 flips to commercial: verify pricing beforehand (unverified) | Maintainer |
| R12 | egui breaking changes across minor versions blocking upgrades | Medium | Low | Pin version in lockfile; deliberate upgrades, never automatic | Architect |

## Current Blockers (before implementation)
1. Maintainer approval on recommendations D1–D14 (09-maintainer-approval.md).
2. T5 verification of oxisynth (only if the Maintainer prefers oxisynth over FluidSynth).
3. License of the SF2 to bundle (D9).
4. D14 (minimum hardware) — XXX.
