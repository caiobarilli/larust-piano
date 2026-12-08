> **Langue :** **Français** · [Português (BR)](../../pt-BR/infra/terraform.md) · [English (US)](../../en-US/infra/terraform.md) · [繁體中文](../../zh-TW/infra/terraform.md)

# Infrastructure — La Rust Piano (Terraform)

Le répertoire [`infra/terraform/`](../../../infra/terraform/README.md) regroupe exclusivement l'Infrastructure as Code (Terraform) du projet **La Rust Piano**, maintenue logiquement séparée de l'application et dotée d'un pipeline indépendant.

## État actuel

- Structure initiale (bootstrap) validée avec Terraform `>= 1.17.0, < 2.0.0`.
- Aucun fournisseur cloud, backend distant ni ressource n'a été déclaré à ce stade (décisions en attente d'approbation du Maintainer).
- Aucune infrastructure n'a été provisionnée (`terraform apply` non exécuté).

## Validation locale (lecture seule / sans provisionnement)

```bash
cd infra/terraform
terraform fmt -check -recursive
terraform init -backend=false
terraform validate
```
