> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-002/03-dependency-matrix.md) · [English (US)](../../../en-US/planning/grill-002/03-dependency-matrix.md) · [繁體中文](../../../zh-TW/planning/grill-002/03-dependency-matrix.md)

# GRILL 002 — Matrice de dépendances (vérification officielle 04/12/2026)

Sources : crates.io/GitHub/sites officiels, via Dependency Matrix Engineer. Les éléments NON VÉRIFIÉS sont signalés — ne pas les traiter comme des faits.

| # | Dépendance | Version | Licence | Maturité | Risque | Note |
|---|---|---|---|---|---|---|
| 1 | midir | 0.11.2 (25/11/2026) | MIT | Élevée (depuis 2015, actif) | Faible | WinMM/WinRT/CoreMIDI/ALSA/JACK/WebMIDI ; Android : NON VÉRIFIÉ |
| 2 | cpal | 0.18.2 (16/08/2026) | Apache-2.0 | Élevée (RustAudio) | Faible | ASIO optionnel exige le SDK Steinberg ; Android via oboe |
| 3 | wgpu | 30.0.2 (12/11/2026) | MIT OR Apache-2.0 | Élevée (churn ~2–3 mois) | Moyen | Over-engineering pour de la 2D simple ; MSRV 1.87 |
| 4 | rust-sdl2 | 0.39.0 (18/11/2026) | MIT (bindings) ; SDL2 zlib | Élevée | Faible | `bundled` exige CMake/Ninja sous Windows |
| 5 | egui | 0.38.0 (01/12/2026) | MIT OR Apache-2.0 | Élevée (breaking changes entre minors) | Faible | eframe couvre fenêtre+rendu (glow/wgpu) |
| 6 | oxisynth | 0.1.0 (25/05/2025) | **LGPL-2.1** | Faible à moyenne (0.1.x, mainteneur unique ; utilisé par Neothesia/xsynth) | Moyen à élevé | LGPL statique exige sources+relink ; T5 (œuvre dérivée de FluidSynth) NON levée dans le code |
| 7 | FluidSynth | 2.5.2 / série stable 2.4.8 | LGPL-2.1-or-later | Très élevée | Faible avec liaison dynamique | Via DLL : usage autorisé même dans un produit fermé (mentionner la LGPL + permettre le remplacement) |
| 8 | TinySoundFont | sans version numérotée | MIT | Moyenne | Faible (technique) | Sans reverb/chorus intégrés ; DSP simplifié → **ÉLIMINÉ pour qualité** |
| 9 | windows-rs | 0.62.2 | MIT OR Apache-2.0 | Élevée (Microsoft) | Faible | WinRT MIDI 1.0 OK ; **nouveaux MIDI Services (Midi2) : SANS crate aujourd'hui** |
| 10 | BASS/BASSMIDI | 2.4.16 | Propriétaire | Élevée (fermée) | Élevé pour futur commercial | Gratuit confirmé UNIQUEMENT non commercial ; tarifs NON VÉRIFIÉS (formulaire) |
| 11 | serde / serde_json | serde 1.x | MIT OR Apache-2.0 | Élevée | Faible | Contrat HTTP JSON versionné |
| 12 | FluidR3_GM.sf2 (candidat à embarquer) | — | **NON VÉRIFIÉ** | — | — | Vérification obligatoire avant d'embarquer (D9) |

## Combinaisons recommandées
- **MIDI** : midir (MIT) avec WinMM en v1. **Sortie** : cpal (Apache-2.0). **Rendu** : egui/eframe (MIT/Apache). **Synthèse** : FluidSynth-DLL (LGPL, liaison dynamique) avec `trait SynthEngine` ; oxisynth = expérience M2 conditionnée à T5. **Contrat** : serde_json.
- Combinaison alternative tout-permissif (si la LGPL est refusée par le Maintainer) : TinySoundFont — **écarté pour qualité lors de ce tour** ; il ne resterait que la synthèse maison (coût élevé) — décision XXX.

## Points en suspens à vérifier
1. T5 : lire le dépôt d'oxisynth (dérivation de FluidSynth + complétude).
2. Licence du SF2 à embarquer (D9).
3. midir-Android (D6/mobile).
4. Tarifs BASS (pertinent uniquement si le veto stratégique est reconsidéré).
