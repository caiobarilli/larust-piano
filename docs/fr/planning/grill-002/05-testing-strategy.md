> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-002/05-testing-strategy.md) · [English (US)](../../../en-US/planning/grill-002/05-testing-strategy.md) · [繁體中文](../../../zh-TW/planning/grill-002/05-testing-strategy.md)

# GRILL 002 — Stratégie de tests

Principe (hérité de la critique GRILL 001) : la testabilité naît de la conception — Clock injectable, loopback MIDI, synthétiseur headless, scène sous forme de données.

## Couches
1. **Unitaire (CI)** : `rp-core` — machine à états des notes/pédale (CC64 maintenue, note-off vs pédale), evaluator avec cas MIDI fixes → faits attendus (assert) ; trait `Clock` factice (temps contrôlé) ; culling temporel de la scène (données pures).
2. **Intégration (CI)** : loopback MIDI scripté → pipeline événement→état→evaluator sans audio ; synthétiseur headless/null (l'application tourne sans audio — concept C13 de Synthesia) ; contrat HTTP avec Laravel testé à l'aide de JSON d'exemple versionnés.
3. **Smoke visuel (CI optionnel)** : `rp-render` produit la scène → snapshot déterministe de la DESCRIPTION de la scène (pas des pixels — egui n'est pas snapshotable ; d'où la séparation).
4. **Banc physique (machine du Maintainer uniquement)** : MPK réel (midi-in→événement→son), A/B de `timeBeginPeriod` (D13), calibration de latence (M0), benchmark de rendu dense (M3).

## Règles
- Aucun test de CI ne dépend d'un périphérique physique, d'audio réel ou d'un réseau externe.
- Cas MIDI de référence versionnés dans le dépôt (fixtures, non enregistrés depuis Synthesia).
- L'evaluator est l'ancre du moteur d'apprentissage : ses cas définissent les critères d'évaluation proposés (justesse de note, timing, sustain) — revue du Maintainer avant M4.
