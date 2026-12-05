# Infraestrutura — la Rust Piano (Terraform)

Este diretório concentra exclusivamente a Infraestrutura como Código (Terraform)
do projeto **la Rust Piano**, mantida logicamente separada da aplicação e com
pipeline independente.

## Estado atual

- Estrutura inicial (bootstrap) validada com Terraform `>= 1.17.0, < 2.0.0`.
- Nenhum provedor de nuvem, backend remoto ou recurso foi declarado nesta etapa
  (decisões pendentes de aprovação do Maintainer).
- Nenhuma infraestrutura foi provisionada (`terraform apply` não executado).

## Validação local (somente leitura / sem provisionamento)

```powershell
terraform fmt -check -recursive
terraform init -backend=false
terraform validate
```
