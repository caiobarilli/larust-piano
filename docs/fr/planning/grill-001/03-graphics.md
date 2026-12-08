> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-001/03-graphics.md) · [English (US)](../../../en-US/planning/grill-001/03-graphics.md) · [繁體中文](../../../zh-TW/planning/grill-001/03-graphics.md)

# GRILL 001 — Graphics Engineer (propositions + révision post-critique)

Statut : proposition (pas une décision). Preuves : docs 03, 04, 05, 08, 00.

## Propositions
1. **Pipeline en couches** (arrière→avant) : fond/piste → notes qui tombent → clavier → étiquettes/retour visuel → UI. Deux familles de rendu : scène de jeu (notes/clavier — rectangles) et texte/2D (étiquettes, partition) — reflète GL (scène) + GDI+ (texte) de Synthesia (C8).
2. **Culling temporel + batching** : n'émettre que les notes dans la fenêtre `t ∈ [now, now+fenêtre]` ; 1 quad instancié par note (couleur/position par attribut) — 1 draw call pour les notes + 1 pour le clavier.
3. **Temporel→spatial** : pixels par seconde (configurable ; l'alternative pixels/beat est notre hypothèse — Synthesia n'a pas mis en évidence ce critère). `y = (t_note − t_now) × px/s`.
4. **Frame** : cible 60 fps (budget ≤ 16,6 ms) ; VSync conditionnel à l'extension (modèle Synthesia — doc 08/C14) avec fallback par timer ; delta-time issu de l'horloge monotone.
5. **Candidats de rendu** (critères pour que le Maintainer élimine et choisisse) : wgpu (portable, complexe), SDL2 2D (simple, batching limité), egui (UI rapide, scène custom), WebView (accessibilité/texte, risque de latence). *(Critique du DA : liste sans élimination = procrastination — voir 06.)*
6. **DPR/accessibilité** : coordonnées logiques → pixels ; `SetProcessDPIAware` de Synthesia (doc 03) confirme le caractère obligatoire du DPI ; contraste élevé, étiquettes configurables.

## Synchronisation visuelle ↔ musicale (RÉVISÉ après critique — T2)
- **Source de vérité = horloge monotone (de type QPC)** ; la position du flux audio **corrige en douceur, ne commande pas**. La formulation de Graphics est la seule compatible avec les preuves du RECON 009 : C15 prouve l'horloge QPC partagée ; le lien UI↔position-du-BASS constitue la lacune 3 du doc 07 (NON observé). L'affirmation du Perf Eng selon laquelle « l'audio est la source de vérité » ne repose sur aucune preuve dans le binaire et a été rétrogradée au rang d'hypothèse.
- Frame : `t_music = clock.now()` → culling → positions ; le thread audio ne bloque jamais le rendu (SRW/atomics, doc 05).
- **Melody practice** : horloge pausable (fige `t_music` en attendant la bonne note — site officiel).

## Leçons de Synthesia (preuves publiques)
- Les étiquettes recalculées par frame constituaient un goulot d'étranglement (10.9 : « major label performance improvement ») → cache de texte rastérisé, invalidation par contenu.
- La liste des morceaux était 100x trop lente (10.8) → catalogue/E-S hors du chemin par frame, chargement lazy/asynchrone.

## Risques
- Deux stacks de rendu (type GL + texte) dupliquent du code ; wgpu pur impose son propre atlas de texte.
- VSync indisponible sur certains pilotes → chemin par timer obligatoire (Synthesia le code explicitement).
- Audio qui commande sans correction douce → les notes « pulsent » (jitter).

## Questions au Maintainer
1. Plateformes v1 : uniquement Windows ou multiplateforme (tranche wgpu vs SDL2) ?
2. Étiquettes/partition dans le MVP ou en phase 2 ?
3. Moteur de rendu propre (wgpu) ou couche d'assemblage (egui/SDL2) — quelle tolérance à la complexité ?
