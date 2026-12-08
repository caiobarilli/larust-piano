> **Language:** [Français](../../fr/infra/terraform.md) · [Português (BR)](../../pt-BR/infra/terraform.md) · **English (US)** · [繁體中文](../../zh-TW/infra/terraform.md)

# Infrastructure — La Rust Piano (Terraform)

The [`infra/terraform/`](../../../infra/terraform/README.md) directory exclusively holds the Infrastructure as Code (Terraform) for **La Rust Piano**, kept logically separated from the application with an independent pipeline.

## Current state

- Initial bootstrap structure validated with Terraform `>= 1.17.0, < 2.0.0`.
- No cloud provider, remote state backend, or resources have been declared at this stage (decisions pending Maintainer approval).
- No infrastructure has been provisioned (`terraform apply` not executed).

## Local validation (read-only / no provisioning)

```bash
cd infra/terraform
terraform fmt -check -recursive
terraform init -backend=false
terraform validate
```
