> **Langue :** **Français** · [Português (BR)](../pt-BR/README.md) · [English (US)](../en-US/README.md) · [繁體中文](../zh-TW/README.md)

# Documentation officielle — La Rust Piano (Français)

*L'élégance du code, l'art du piano.*

Bienvenue dans l'espace de documentation canonique (**français**) de **La Rust Piano**, un assistant musical open source sous licence [MIT](../../LICENSE).

Pour la présentation générale, les commandes de démarrage rapide, Docker, la stack validée et les prérequis, consulter le [`README.md` principal à la racine](../../README.md).

---

## Index de la documentation

### I. Guides, Benchmarks et Infrastructure as Code
- [Protection locale — Git Hooks (Lefthook + Gitleaks)](guides/git-hooks.md) — installation, fonctionnement `pre-commit` / `pre-push` et règles WSL/AGY/OpenCode.
- [Banc de calibration M0/R02](benchmarks/m0-calibration.md) — spécifications D14 vérifiées, protocole bare metal et statut D13.
- [Infrastructure Terraform](infra/terraform.md) — présentation et validation en lecture seule de `infra/terraform/`.

### II. Recherche technique — Dossier Synthesia (RECONs 001–009)
- [00-index.md](research/synthesia/00-index.md) — sommaire complet de l'étude technique statique (MIDI, moteur audio, graphisme, horloge, concurrence, expérience d'apprentissage, carte d'architecture et analyse Ghidra ciblée).

### III. Planification et sessions d'architecture (Propositions — non approuvées unilatéralement)
- **Grill 001 :** [00-summary.md](planning/grill-001/00-summary.md) · [Décisions ouvertes D1–D14](planning/grill-001/07-open-decisions.md)
- **Grill 002 :** [00-summary.md](planning/grill-002/00-summary.md) · [Décisions techniques](planning/grill-002/01-technical-decisions.md) · [Architecture proposée](planning/grill-002/02-proposed-architecture.md) · [Matrice de dépendances](planning/grill-002/03-dependency-matrix.md) · [Registre des risques](planning/grill-002/04-risk-register.md) · [Feuille de route](planning/grill-002/08-development-roadmap.md) · [Approbations du Maintainer](planning/grill-002/09-maintainer-approval.md)

### IV. Décisions approuvées et gouvernance
- Les décisions officiellement approuvées par le Maintainer résident dans [`.ai/adr/`](../../.ai/adr/0003-motor-musical-m0-r01.md) (mémoire opérationnelle unique, non dupliquée par langue).
- **Architecture & ADRs publiés :** [Contrat du Catalogue Musical (ADR 0010)](architecture/catalog-contract.md) · [Robustesse Audio RT et Freeplay (ADR 0012 — GRILL 005)](architecture/adr-0012-audio-freeplay.md)
