> **Idioma:** [Français](../../fr/infra/terraform.md) · **Português (BR)** · [English (US)](../../en-US/infra/terraform.md) · [繁體中文](../../zh-TW/infra/terraform.md)

# Infraestrutura — La Rust Piano (Terraform)

O diretório [`infra/terraform/`](../../../infra/terraform/README.md) concentra exclusivamente a Infraestrutura como Código (Terraform) do projeto **La Rust Piano**, mantida logicamente separada da aplicação e com pipeline independente.

## Estado atual

- Estrutura inicial (bootstrap) validada com Terraform `>= 1.17.0, < 2.0.0`.
- Nenhum provedor de nuvem, backend remoto ou recurso foi declarado nesta etapa (decisões pendentes de aprovação do Maintainer).
- Nenhuma infraestrutura foi provisionada (`terraform apply` não executado).

## Validação local (somente leitura / sem provisionamento)

```bash
cd infra/terraform
terraform fmt -check -recursive
terraform init -backend=false
terraform validate
```
