> **語言：** [Français](../../../fr/planning/grill-002/07-infrastructure.md) · [Português (BR)](../../../pt-BR/planning/grill-002/07-infrastructure.md) · [English (US)](../../../en-US/planning/grill-002/07-infrastructure.md) · **繁體中文**

# GRILL 002 —— 基礎設施與 CI/CD（Terraform、獨立管線）

前提：公開作品集；簡單至上；應用程式與基礎設施管線分離；Terraform 分離。

## 儲存庫/管線
1. **應用程式儲存庫（La Rust Piano）**——「app」管線：lint/clippy/fmt → 單元+整合測試（headless CI：假時鐘、loopback、null 合成器）→ Windows 建置（釘選版本：midir 0.11.2、cpal 0.18.2、egui 0.38、FluidSynth 2.4.8）→ 成品（二進位 + FluidSynth.dll + 內建 SF2）→ 手動 release 標籤。
2. **Laravel 平台儲存庫**——「web」管線：composer test/pest → Docker 映像建置 → 部署。
3. **基礎設施儲存庫（Terraform）**——「infra」管線：fmt/validate/plan → 手動 apply（永不自動）；遠端 state；**應用**程式管線絕不改動基礎設施。
- 獨立規則：應用程式管線絕不佈建基礎設施；基礎設施管線絕不發布應用程式成品。

## 環境（作品集最低需求）
- Windows 開發機（Maintainer）= 實體測試台（基準 M0–M4）。
- Laravel 平台託管：1 台簡單主機/實例（Docker Compose）由 Terraform 佈建 —— 代管 SQL 基礎或主機上的 SQL；備份。
- CI：標準 runner（GitHub Actions/Azure —— Maintainer 選擇 XXX）；v1 無自架 runner。
- Docker 4/6 GB：作為負載基準（測試台 B）的限制器，不作為桌面應用程式環境（桌面應用程式跑在真 Windows 上 —— 容器中無音訊/MIDI）。

## 基礎設施安全
- 密鑰存於 CI 的密鑰管理器，永不入儲存庫；Terraform state 存取受限；唯一公開端點（Web 平台）走 HTTPS；應用程式內無內建密鑰（對 Laravel 的存取為公開讀取 + 冪等 POST —— 設定檔認證：若 Maintainer 想要帳號則為 XXX）。

## v1 絕不做的事
- CDN、自動擴縮、多重環境（staging）、付費可觀測性 —— 作品集不需要；應用程式遙測：不做。
