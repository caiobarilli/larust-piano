> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-001/06-critical-review.md) · [English (US)](../../../en-US/planning/grill-001/06-critical-review.md) · [繁體中文](../../../zh-TW/planning/grill-001/06-critical-review.md)

# GRILL 001 — Devil's Advocate (critique consolidée)

Sources : propositions des 5 spécialistes (01–05) + tensions T1–T8 du coordinateur.

## Attaques sévères (vérifiées face aux preuves)

1. **T2 RÉSOLUE PAR PREUVE — contre le Perf Eng.** L'horloge de Synthesia est QPC (C15, partagée avec `win10-midi.dll`) ; le lien UI↔position-du-BASS est la lacune 3 du doc 07 (NON observé). « L'audio est la source de vérité du temps » = hypothèse sans preuve. Ce qui survit : **l'horloge QPC monotone commande ; la position du flux corrige** (formulation de Graphics).
2. **Objectifs de latence incohérents entre eux.** Tampon 5–10 ms (Audio) + frame 16,6 ms (Graphics) consomment déjà l'e2e ≤ 10 ms ; voix 64 (Perf) vs 128 (Audio) — deux chiffres, zéro mesure. Des objectifs sans banc de test = de la prose. → Rétrogradés au rang d'aspirations (05) ; le benchmark bare-metal devient un prérequis.
3. **Docker comme banc de latence s'autodétruit (T6).** Le Perf Eng reconnaît lui-même des timers dégradés et un audio null en VM — puis propose d'y valider p99 ≤ 1 ms. Docker ne vaut que pour le débit et la mémoire. Latence = bare metal Windows.
4. **T5 = risque juridique non vérifié.** oxisynth est une traduction/réimplémentation de FluidSynth (LGPL) ; s'il s'agit d'une œuvre dérivée, il hérite des obligations de licence. Personne n'a ouvert le dépôt. Deux poids, deux mesures : le « veto probable sur BASS » a fait l'objet d'une vérification ; le candidat préféré, non. → décision bloquée jusqu'à vérification.
5. **« Accords = NoteOn simultanés » est un modèle naïf.** Synthesia utilise `MidiState`/`Track`/`Event`/`Channel` AVEC ÉTAT (C6) : une note maintenue par la pédale CC64 n'est pas « simultanée ». Melody practice et l'evaluator ont besoin d'une sémantique de note à états. → `MidiEvent` minimal conservé, mais avec une machine à états des notes/pédales au-dessus (et non une coalescence temporelle).
6. **`timeBeginPeriod` : l'hypothèse d'Audio contredit les preuves.** C9 montre que Synthesia UTILISE `timeBeginPeriod`. L'écarter avant de mesurer = parier contre l'unique preuve disponible. → conserver jusqu'à mesure.
7. **4 candidats de rendu sans critère d'élimination** = procrastination. → le Maintainer élimine à partir des critères du doc 03 (3).
8. **« Facade Rust à peu de commandes » + UI web = réinvention de RPC.** Si Laravel/web pilote la session (T7/T8), des pipes avec marshalling manuel coûtent la complexité de gRPC sans ses avantages. → frontière bloquée tant que fenêtre native vs web n'est pas tranché.

## Ce qui a survécu (attaqué et resté debout)
- Trait `MidiBackend` + identifiants stables + loopback de test (reflète C6 — 3 backends derrière `MidiComm*`).
- Dégradation gracieuse + version gate du synthétiseur (C13).
- PHP hors du chemin audio ; hot path sans allocation par événement (par principe).
- Horloge injectable + MIDI loopback + moteur de rendu offscreen (seule testabilité concrète proposée).
- Pipeline en couches + culling temporel (structure, pas implémentation).
- Coupes v1 de l'Architect (anti-complexité).

## Contradictions entre spécialistes (registre)
- 64 vs 128 voix (Perf vs Audio) — ouverte.
- WinRT préféré (MIDI) vs 1-backend-v1 (Architect) — la critique a arbitré le socle WINMM comme cohérent avec « fallback » ; décision finale = Maintainer (T1).
- `tick_µs` vs position de flux (T3) — deux hypothèses (lacune 3 du doc 07) ; exige un décideur unique.
- « Audio source de vérité » (Perf) × « audio corrige » (Graphics) — résolue par preuve (1).

## Décisions que la critique renvoie au Maintainer
1. Vérifier la licence et la complétude d'oxisynth AVANT tout engagement sur SF2 en Rust — ou assumer d'emblée FluidSynth FFI (LGPL).
2. T1 : un seul backend en v1 — WINMM (universel) ou WinRT — et clore l'hypothèse multiplateforme.
3. T8/T7 : fenêtre native vs web — bloque la frontière Laravel↔Rust ; si web, « peu de commandes » devient un protocole documenté.
4. Banc bare-metal Windows + MIDI physique = prérequis à tout objectif de latence.
5. `timeBeginPeriod` : mesurer avant d'écarter.
