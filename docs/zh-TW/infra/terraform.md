> **語言：** [Français](../../fr/infra/terraform.md) · [Português (BR)](../../pt-BR/infra/terraform.md) · [English (US)](../../en-US/infra/terraform.md) · **繁體中文**

# 基礎設施 — La Rust Piano（Terraform）

[`infra/terraform/`](../../../infra/terraform/README.md) 目錄僅包含 **La Rust Piano**
專案的基礎設施即程式碼（Terraform），在邏輯上與應用程式分開維護，並擁有獨立的管線。

## 目前狀態

- 初始結構（bootstrap）已以 Terraform `>= 1.17.0, < 2.0.0` 驗證。
- 此階段尚未宣告任何雲端供應商、遠端 backend 或資源（決策等待 Maintainer 核准）。
- 尚未佈建任何基礎設施（未執行 `terraform apply`）。

## 本機驗證（唯讀 / 無佈建）

```bash
cd infra/terraform
terraform fmt -check -recursive
terraform init -backend=false
terraform validate
```
