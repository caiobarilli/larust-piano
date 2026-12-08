> **Language:** [Français](../../../fr/research/synthesia/06-learning-experience.md) · [Português (BR)](../../../pt-BR/research/synthesia/06-learning-experience.md) · **English (US)** · [繁體中文](../../../zh-TW/research/synthesia/06-learning-experience.md)

# RECON 008 — Synthesia Learning Experience (Public Documentation)

Primary sources: synthesiagame.com (official website) and readme.html shipped in the directory
(`_ref\Synthesia\readme.html`, Synthesia 10.9). Binary inspected only for component names
(strings), with no resource extraction.

## Analyzed Version

- **Synthesia 10.9** (readme.html and website agree; 10.9 from Dec 2022). 8/8 hashes validated
  by Session Assistant (RECON 002×004).

## Practice Modes (Official Website)

- **Melody Practice**: "Synthesia waits for you to play the correct note before moving on"
  — playback driven by learner input.
- **Practice Hands Separately**: choose which hand to practice; Synthesia plays the rest.
- **Recital**: present in readme and as a string in the binary — performance mode
  (detailed description not retrieved from the website in this round).
- **Free Play** (10.9 highlight): key signature for chords, more complete recording,
  multiple input instruments, gear menu with additional settings (e.g., style volume).
- **Sheet music**: toggleable sheet music; full-screen navigation reworked in 10.8.
- **Labels**: note labels on keyboard/channel, with an animated "next note" marker (10.9).

## Recognition and Evaluation

- "Immediate feedback shows how you played. Long term tracking shows how you're improving"
  (website) — immediate feedback + long-term tracking.
- **Finger Number Hints**: "Remind yourself which finger is best using a simple one-click
  gesture" — fingering suggestions.
- Strings in the binary: `Practice`, `Notebook`, `Recital`, `Melody` — consistent component/mode
  names (internal semantics unverified).

## Learning Progress Tracking

- Notebook (`Notebook` string) — component name; long-term progress features documented only
  generically on the website in this round.

## Hardware and Media Support

- **Lighted Keyboard**: "See upcoming notes in melody practice right on your lighted keyboard"
  — upcoming-note preview output for lighted keyboards (via MIDI out; internal mechanism NOT
  statically observed in this phase).
- Content: 150 included songs, Music Store (MIDI/extras), any MIDI file;
  **MusicXML** loadable since 10.8 (extra musical information not yet used to draw sheet music,
  per changelog).
- Commercial unlock: "Unlock for $39 $29" (public product information; activation mechanism
  EXCLUDED from investigation by restriction).

## Binary ↔ Documentation Cross-Confirmation

- `FallingNotes`, `Melody`, `Recital`, `Practice`, `Notebook` present in the binary — consistent
  with public documentation terminology. Internal usage of each component: UNVERIFIED.

## Limitations

- Detailed support/help pages were not scraped in this round (budget); the dossier relies on the
  homepage + readme changelog.
- No binary resources extracted; no copies of proprietary material included here.
