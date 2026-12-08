# ADR 0013 — Gouvernance Documentaire et Internationalisation Différée

- **Statut :** Approuvé
- **Date :** 2026-12-08
- **Décideur :** Maintainer
- **Relations avec les ADRs antérieurs :** préserve intégralement [ADR 0001](0001-fundacao.md), [ADR 0002](0002-devsecops-e-releases.md), [ADR 0004](0004-git-hooks-locais.md), [ADR 0011](0011-arquitetura-sintese-rustysynth-e-soundfonts-sf2.md) et [ADR 0012](0012-robustesse-moteur-audio-et-freeplay-grill-005.md) (dont la livraison quadrilingue déjà réalisée est intégralement conservée).

## Contexte

Le dépôt maintient aujourd'hui une parité documentaire publique stricte sur 4 langues (`docs/{fr,pt-BR,en-US,zh-TW}/`, 36 documents par langue, vérifiée par [`scripts/check-docs-i18n.py`](../../scripts/check-docs-i18n.py) en `pre-commit`, `pre-push` et CI). Or, durant les incréments techniques actifs (notamment les Incréments 1 à 4 de l'[ADR 0012](0012-robustesse-moteur-audio-et-freeplay-grill-005.md)), traduire systématiquement chaque évolution documentaire en 4 langues à chaque itération génère un coût répétitif élevé sans valeur immédiate pour l'ingénierie, tout en risquant des désynchronisations intermédiaires.

Le projet a besoin d'une règle claire conciliant vélocité documentaire en développement, rigueur de traçabilité en français (langue canonique) et préservation intégrale des contrôles automatisés existants.

## Décision

Pendant toute la phase de développement actif :

1. **ADRs opérationnels en français dans `.ai/adr/` :** toute nouvelle décision d'architecture est formalisée en **français** (langue canonique) dans `.ai/adr/` sans duplication immédiate dans `docs/{fr,pt-BR,en-US,zh-TW}/`.
2. **Points de vérité vivants :** seuls les ADRs dans `.ai/adr/`, la file de travail ([`.ai/fila.md`](../fila.md)) et le [`README.md`](../../README.md) principal à la racine (en français canonique, avec son sélecteur de langues préservé) sont maintenus à jour à chaque jalon.
3. **Internationalisation publique différée :** la mise à jour et l'extension de la documentation publique multilingue (`docs/{fr,pt-BR,en-US,zh-TW}/`) sont reportées à l'**étape finale de consolidation du projet**, en une passe cohérente couvrant `fr`, `pt-BR`, `en-US` et `zh-TW`.
4. **Préservation de l'existant :** l'intégralité de la documentation multilingue déjà publiée dans `docs/{fr,pt-BR,en-US,zh-TW}/` — y compris la livraison de l'ADR 0012 (`docs/*/architecture/adr-0012-audio-freeplay.md`) — est **conservée intacte**.
5. **Suivi des pendances documentaires :** tout écart intentionnel entre les décisions actives (`.ai/adr/`, `README.md`) et les guides/index publics multilingues est enregistré explicitement dans [`.ai/fila.md`](../fila.md) en vue de la consolidation finale quadrilingue.

## Analyse d'impact sur les règles de gouvernance et vérifications i18n

Aucun contrôle n'est désactivé, affaibli ni masqué :

- **[`scripts/check-docs-i18n.py`](../../scripts/check-docs-i18n.py) (hooks [`lefthook.yml`](../../lefthook.yml) + CI) :**
  - `check_parity()` compare uniquement les arborescences `docs/{fr,pt-BR,en-US,zh-TW}/`. Comme les nouveaux ADRs opérationnels résident dans `.ai/adr/` (hors `docs/`), la parité 1:1 existante (36 docs × 4 langues) reste **100 % verte** sans aucune modification du script.
  - `check_selectors()` vérifie la première ligne de `README.md`, `infra/terraform/README.md` et de chaque document sous `docs/*/`. Le sélecteur en ligne 1 du `README.md` reste intact et vérifié.
  - `check_relative_links()` vérifie tous les liens relatifs dans `README.md`, `docs/**/*.md` et `.ai/**/*.md`. Tout lien ajouté dans `README.md` ou `.ai/adr/` continue d'être audité automatiquement.
- **[`scripts/check-ai-governance.sh`](../../scripts/check-ai-governance.sh) :**
  - Continue de faire respecter les plafonds de lignes déclarés dans `.ai/*.md` (`.ai/fila.md` <= 70 lignes, `.ai/regras.md` <= 80 lignes) et les liens symboliques `.agents/skills/*`.
- **[`.ai/regras.md`](../regras.md) :** mis à jour pour refléter les 4 langues existantes et cette politique d'internationalisation différée.

## Conséquences

- Élimine les traductions répétitives incrément par incrément tout en maintenant un `README.md`, une file `.ai/fila.md` et des ADRs canoniques à jour.
- Zéro relâchement des gates CI/Lefthook (`check-docs-i18n.py` et `check-ai-governance.sh` restent strictement bloquants).
- Crée une dette documentaire publique **explicite et suivie** (consolidation finale quadrilingue enregistrée dans `.ai/fila.md`), à solder avant la release finale.

## Sources

- [ADR 0004](0004-git-hooks-locais.md), [ADR 0011](0011-arquitetura-sintese-rustysynth-e-soundfonts-sf2.md), [ADR 0012](0012-robustesse-moteur-audio-et-freeplay-grill-005.md).
- [`scripts/check-docs-i18n.py`](../../scripts/check-docs-i18n.py), [`scripts/check-ai-governance.sh`](../../scripts/check-ai-governance.sh), [`lefthook.yml`](../../lefthook.yml), [`.ai/regras.md`](../regras.md), [`.ai/fila.md`](../fila.md).
