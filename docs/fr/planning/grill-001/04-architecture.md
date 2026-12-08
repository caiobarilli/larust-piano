> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-001/04-architecture.md) · [English (US)](../../../en-US/planning/grill-001/04-architecture.md) · [繁體中文](../../../zh-TW/planning/grill-001/04-architecture.md)

# GRILL 001 — Software Architect (propositions + révision post-critique)

Statut : proposition (pas une décision). Stack centrale Laravel+Rust fixée par le Maintainer (non remise en cause). Preuves : docs 07, 00, 01, 02, 08.

## 1. Modularisation Laravel ↔ Rust

| Responsabilité | Côté | Base |
|---|---|---|
| Catalogue de morceaux (import MIDI/MusicXML, métadonnées, recherche) | Laravel | CRUD, stockage ; leçon 10.8 (song list 100x) |
| Profils, progression, statistiques (`stat*` de C16) | Laravel | persistance + écrans web |
| Sessions de pratique | Laravel | historique |
| Temps réel : horloge, MIDI, synthèse, évaluation note par note, rendu | Rust | latence/déterminisme (C9/C15 ; synthèse événementielle doc 02) |

**Frontières (critères, pas choix final)** : FFI écarté car il couple les domaines de crash (la synthèse pourrait faire tomber le serveur web) ; named pipes/binaire pour les flux d'événements ; gRPC surdimensionné en v1. Critère départageant : latence+backpressure → pipe ; CRUD → HTTP de Laravel. *(Critique T8 : si l'UI du jeu est web, la « facade Rust à quelques commandes » devient un véritable protocole — il faudra le documenter ou adopter un RPC formel ; bloque la frontière principale.)*

**« Facade Rust »** : peu de commandes (`init`, `load_song`, `start`, `stop`, `event_in`, `state_out`) — reflète les contrats étroits de Synthesia (`GetProcAddress` par symbole, C13).

## 2. Cycle de vie des événements → modules (contrats recréés, pas de code)
1. `midi-input` (Rust) : découverte + callbacks → `MidiEvent` unique ; trait `MidiBackend`.
2. `sequencer` (Rust) : pistes/marqueurs → ordonnance par tick ; **trait Clock injectable** (la dérivation de l'horloge reste une lacune ouverte dans Synthesia — doc 07 lacune 3 ; la nôtre devient : QPC monotone commande, position du flux corrige — décision de la critique T2, appuyée sur C15).
3. `synth-out` (Rust) : événements → moteur de synthèse (BASSMIDI vs lib SF2 Rust = décision ouverte, licence).
4. `evaluator` (Rust) : attendu×réalisé → faits agrégés par fin de phrase (pas par note).
5. `progress` (Laravel) : consomme les faits, persiste, affiche.

## 3. Testabilité
- Horloge injectable (trait Clock) ; MIDI loopback/scripté (Synthesia ne l'expose pas — nous devrions le faire) ; moteur de rendu offscreen (surface abstraite dès le jour 1) ; synthétiseur headless avec dégradation gracieuse (C13) ; evaluator avec cas MIDI fixes → faits attendus.

## 4. Portabilité (à préparer dès maintenant)
Traits sur : découverte des périphériques (`DeviceEnumerator` — SetupDi/CM_* relève de C7), backends MIDI, sortie audio, Clock, surface de rendu. GDI+/WGL restent cantonnés au backend, jamais dans le domaine.

## 5. Coupes de complexité en v1 (anti-Synthesia)
1 backend MIDI + loopback (pas 3) ; fail-fast du synthétiseur (le gating fin de C13 relève de la phase 2) ; 1 SF2 embarqué (sans `FontInitUser`) ; pas de Bluetooth (`is_bluetooth` écarté) ; pas de réseau/store (H2/H3 écartés) ; 3–4 métriques de profil (rythme, mélodie, total) — C16 éclaire le schéma, pas l'UI.

## Risques
- La duplication du modèle musical PHP↔Rust peut diverger → contrat unique versionné, généré depuis Rust.
- Mauvaise frontière choisie trop tôt = réécriture → PoC de pipe avec latence mesurée avant de figer.
- Licence du moteur de synthèse non tranchée (BASS payant ; oxisynth dérivé LGPL NON vérifié — critique T5).

## Questions au Maintainer
1. UI du jeu : fenêtre native (Rust) ou web ? — BLOQUE la frontière principale.
2. Moteur de synthèse : BASS (licence) ou lib SF2 (vérifier la licence d'oxisynth au préalable) ?
3. PoC de pipe avec latence mesurée avant de décider de l'IPC ?
4. v1 : combien de métriques de profil obligatoires ?
