> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-001/02-audio.md) · [English (US)](../../../en-US/planning/grill-001/02-audio.md) · [繁體中文](../../../zh-TW/planning/grill-001/02-audio.md)

# GRILL 001 — Audio Engineer (propositions)

Statut : proposition (pas une décision). Preuves : docs 02, 04, 05, 08, 00.

## Propositions
1. **Moteur musical en 3 modules découplés** : (a) file d'événements MIDI horodatés ; (b) synthétiseur orienté soundfont SF2/SF3 ; (c) backend de sortie avec callback de tampon. Reflète le modèle observé dans Synthesia (`BASS_MIDI_StreamCreate` + `StreamEvents`/`StreamEvent` — synthèse événementielle, et non par fichier).
2. **Critères de sélection avant le choix des bibliothèques** (décision = Maintainer) : licence (commercial ? GPL ?), latence de callback stable, portabilité Win/Mac/Linux, maturité en Rust, coût de maintenance.
   - Candidats par caractéristique (sans décision) : **oxisynth** (fork Rust de FluidSynth), **FluidSynth via FFI** (LGPL), **TinySoundFont** (C, MIT, via FFI), synthèse maison ; sortie : **CPAL** (WASAPI/CoreAudio/ALSA/ASIO) ou WASAPI direct.
   - **BASS+BASSMIDI via FFI** = réplique de Synthesia, mais licence commerciale payante (doc 00) — veto probable en cas d'usage commercial.
3. **Synthétiseur intégré avec dégradation gracieuse** (enseignement C13) : initialisation versionnée → échec ⇒ l'application continue sans audio interne (le MIDI externe reste actif), message équivalent ; contrôle de version explicite (Synthesia rejette BASSMIDI ≤ 2.4.14) ; fallback en cascade avec messages par étape (bibliothèque introuvable / symbole absent / version incorrecte).
4. **Clock** : horloge monotone unique (Rust `Instant` = QPC sous Windows) partagée ; événements injectés par position dans le flux ; `timeBeginPeriod` potentiellement dispensable si l'ordonnancement réside dans le thread de callback audio (hypothèse).
5. **Objectifs numériques de départ** (propositions à calibrer) : note→son ≤ 10 ms (tampon de sortie ~5–10 ms) ; jitter de callback < 1 ms ; polyphonie ≥ 128 voix (hypothèse) ; rendu/UI dans un thread séparé de l'audio (modèle Synthesia doc 05).

## Preuves
- Synthèse événementielle + SF2/SF3 + `FontInitUser` (soundfont personnalisable) : doc 02.
- Dégradation + version gate : doc 08/C13 (chaînes de MidiComm_bass).
- QPC partagé / `timeBeginPeriod` / priorité de thread : docs 04–05 (capacité confirmée ; sémantique non observée).

## Risques
- BASS est le seul synthétiseur à « preuve complète » ; les candidats Rust auront un comportement différent (hypothèse).
- Une latence ≤ 10 ms peut exiger un backend exclusif (WASAPI) — conflit possible avec d'autres applications.
- La qualité de synthèse de TinySoundFont est potentiellement inférieure à celle de FluidSynth/BASSMIDI (hypothèse).

## Questions au Maintainer
1. Le produit sera-t-il commercial ? (écarte/autorise BASS et conditionne toutes les licences)
2. Les soundfonts utilisateur sont-ils requis ou l'application embarque-t-elle son propre soundfont ?
3. Latence cible : 10 ms ou moins (implique un backend exclusif sous Windows) ?
