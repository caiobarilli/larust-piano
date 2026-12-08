> **Langue :** **Français** · [Português (BR)](../../../pt-BR/planning/grill-002/07-infrastructure.md) · [English (US)](../../../en-US/planning/grill-002/07-infrastructure.md) · [繁體中文](../../../zh-TW/planning/grill-002/07-infrastructure.md)

# GRILL 002 — Infrastructure et CI/CD (Terraform, pipelines indépendants)

Prémisses : portfolio public ; simplicité ; pipelines indépendants pour l'application et l'infrastructure ; Terraform séparé.

## Dépôts/pipelines
1. **Dépôt de l'application (La Rust Piano)** — pipeline « app » : lint/clippy/fmt → tests unitaires+intégration (CI headless : horloge factice, loopback, synthétiseur null) → build Windows (épingler les versions : midir 0.11.2, cpal 0.18.2, egui 0.38, FluidSynth 2.4.8) → artefact (binaire + FluidSynth.dll + SF2 embarqué) → tag de release manuel.
2. **Dépôt de la plateforme Laravel** — pipeline « web » : composer test/pest → build de l'image Docker → déploiement.
3. **Dépôt d'infrastructure (Terraform)** — pipeline « infra » : fmt/validate/plan → apply manuel (jamais automatique) ; state distant ; AUCUN changement d'infra via le pipeline de l'application.
- Règle d'indépendance : le pipeline de l'application ne provisionne JAMAIS d'infrastructure ; celui de l'infrastructure ne publie JAMAIS d'artefact de l'application.

## Environnement (minimum pour un portfolio)
- Machine de développement Windows (Maintainer) = banc physique (benchmarks M0–M4).
- Hébergement de la plateforme Laravel : 1 hôte/instance simple (Docker Compose) provisionné par Terraform — base SQL managée ou sur l'hôte ; sauvegardes.
- CI : runner standard (GitHub Actions/Azure — choix XXX du Maintainer) ; pas de runners auto-hébergés en v1.
- Docker 4/6 Go : utilisé comme limiteur pour le benchmark de charge (banc B), pas comme environnement de l'application desktop (l'application desktop tourne sur un vrai Windows — pas d'audio/MIDI en conteneur).

## Sécurité d'infrastructure
- Secrets stockés dans le gestionnaire de secrets de la CI, jamais dans le dépôt ; state Terraform à accès restreint ; HTTPS sur l'unique endpoint public (plateforme web) ; aucun secret embarqué dans l'application (l'accès à Laravel est public en lecture + POST idempotent — authentification de profil : XXX si le Maintainer souhaite des comptes).

## Ce qu'il NE FAUT PAS faire en v1
- CDN, autoscaling, environnements multiples (staging), observabilité payante — un portfolio n'en a pas besoin ; télémétrie de l'application : non.
