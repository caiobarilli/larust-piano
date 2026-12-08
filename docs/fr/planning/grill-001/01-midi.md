> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-001/01-midi.md) · [English (US)](../../../en-US/planning/grill-001/01-midi.md) · [繁體中文](../../../zh-TW/planning/grill-001/01-midi.md)

# GRILL 001 — MIDI Engineer (propositions)

Statut : proposition (pas une décision). Preuves : docs/research/synthesia/01-midi.md, 07-architecture-map.md, 08-deep-analysis-recon009.md ; validation MIDI réelle (Win11 24H2).

## Validation MIDI réelle (confirmée par le coordinateur)
- AKAI MPK Mini Mk II : USB `VID_09E8&PID_0045` interface MI_01, Status OK, pilote Microsoft USB MIDI class-compliant (versions 10.0.26100.x).
- Windows MIDI Services (MIDI 2.0/WinRT) actif : endpoint `MidiEndpoint` « MPK Mini Mk II » (`SWD\MIDISRV\MIDIU_KSA_…`) + 2 endpoints MMDEVAPI.
- WinMM : 1 port IN (« MPK Mini Mk II »), 2 ports OUT (« Microsoft GS Wavetable Synth », « MPK Mini Mk II »).
- Capacité à recevoir des événements : port d'entrée existant ; le test avec touche enfoncée dépend du Maintainer.

## Propositions
1. **Couche d'abstraction propre (trait Rust)** `MidiBackend` : `enumerate()`, `open_in(id)`, `open_out(id)`, `poll()`/callback, `send()`, `close()` ; identifiants stables (VID/PID+interface) pour persister la sélection ; un seul type `MidiEvent` dans le contrat — les backends se contentent de traduire.
2. **Multiples backends par caractéristique, fallback à l'exécution** (reflète les 3 backends de Synthesia — doc 01) :
   - WINMM (`midiIn*/midiOut*`) : faible latence de callback, API stable, sync `timeBeginPeriod` ; ancienne API C, callbacks réentrants.
   - WinRT (`MidiEndpoint`) : découverte riche, MIDI 2.0 futur ; MIDI Services déjà actif sur l'hôte.
   - Cross-platform (candidat : bindings de type `midir` ou wrapper propre) : requis si macOS/Linux entre dans le périmètre.
   - Synthèse interne : les événements MIDI-in alimentent également le moteur audio (équivalent à `MidiCommOutBass`).
   - Critères de sélection : latence mesurée, effort unsafe, maintenance, hot-plug, licence, MIDI 2.0 réel.
3. **Modèle d'événements minimal** : `MidiEvent { tick_µs: u64, channel: u8, kind }`, `kind ∈ {NoteOn{note,velocity}, NoteOff{note}, Control{cc,value}, ProgramChange{program}}`. Accords = NoteOn simultanés (pas de type « accord ») ; pédales = CC 64/66/67 bruts + helpers.

## Justifications + preuves
- Synthesia adopte la même conception : 3 backends derrière `MidiComm/In/Out/OutWindows/OutBass` (doc 01/07).
- Le wrapper WinRT de Synthesia expose des exports étroits (`winrt_open_midi_in_port`, `port_count`, `port_is_bluetooth`) — un contrat de port réduit suffit ; la découverte (SETUPAPI/CFGMGR32) est séparée du port (doc 07 flux 1).
- Les CC entrent dans le chemin d'événements de BASSMIDI (doc 02) — les pédales passent par le même canal d'événements.
- Horloge QPC partagée entre l'hôte et le wrapper (doc 08, C15) — horodatage dans l'événement, pas dans le backend.

## Risques
- Latence callback WINMM vs WinRT (threads distincts) : mesurer avant de choisir (hypothèse : différence < 10 ms sans incidence).
- Hot-plug : aucune preuve sur la manière dont Synthesia le gère ; proposition de ré-énumération sur erreur.
- Bibliothèques Rust MIDI : maintenance et code unsafe variables ; un binding WINMM propre reste léger (~10 fonctions).

## Divergences prévisibles
- v1 avec 1 backend (WINMM) vs l'ensemble de 3 de Synthesia (chaque backend a un coût de test).
- MIDI 2.0 (UMP) essentiel ? Aucune preuve côté Synthesia ; le MPK est en 1.0.

## Questions au Maintainer
1. macOS/Linux font-ils partie du périmètre de la v1 ?
2. Une défaillance de backend doit-elle être silencieuse ou visible dans l'UI ?
3. Le clavier lumineux (MIDI-out) entre-t-il dans la v1 ?
