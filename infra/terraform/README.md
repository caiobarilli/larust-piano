> **Langue :** **Français** · [Português (BR)](../../docs/pt-BR/infra/terraform.md) · [English (US)](../../docs/en-US/infra/terraform.md) · [繁體中文](../../docs/zh-TW/README.md)

# Infrastructure — La Rust Piano (Terraform)

Ce répertoire regroupe exclusivement l'Infrastructure as Code (Terraform) du projet **La Rust Piano**, maintenue logiquement séparée de l'application et dotée d'un pipeline indépendant.

## État actuel

- Structure initiale (bootstrap) validée avec Terraform `>= 1.17.0, < 2.0.0`.
- Aucun fournisseur cloud, backend distant ni ressource n'a été déclaré à ce stade (décisions en attente d'approbation du Maintainer).
- Aucune infrastructure n'a été provisionnée (`terraform apply` non exécuté).

## Validation locale (lecture seule / sans provisionnement)

```bash
terraform fmt -check -recursive
terraform init -backend=false
terraform validate
```
