> **語言：** [Français](../fr/README.md) · [Português (BR)](../pt-BR/README.md) · [English (US)](../en-US/README.md) · **繁體中文**

# La Rust Piano 官方文件（繁體中文）

*程式碼的優雅，鋼琴的藝術。*

歡迎來到 **La Rust Piano** 的文件空間——這是一套以 [MIT](../../LICENSE) 授權的開源音樂輔助系統。

關於整體簡介、快速啟動指令、Docker、已驗證的技術棧與前置條件，請參閱[根目錄的主 `README.md`](../../README.md)。

---

## 文件索引

### I. 指南、基準測試與基礎設施即程式碼
- [本機防護 — Git Hooks（Lefthook + Gitleaks）](guides/git-hooks.md) — 安裝、`pre-commit` / `pre-push` 運作方式與 WSL/AGY/OpenCode 規則。
- [M0/R02 校準基準](benchmarks/m0-calibration.md) — 已驗證的 D14 規格、裸機測試程序與 D13 狀態。
- [Terraform 基礎設施](infra/terraform.md) — `infra/terraform/` 的介紹與唯讀驗證。

### II. 技術研究 — Synthesia 研究檔案（RECON 001–009）
- [00-index.md](research/synthesia/00-index.md) — 靜態技術研究的完整目錄（MIDI、音訊引擎、圖形、時鐘、並行、學習體驗、架構地圖與 Ghidra 定向分析）。

### III. 規劃與架構會議（提案——未經單方面核准）
- **Grill 001：** [00-summary.md](planning/grill-001/00-summary.md) · [未決事項 D1–D14](planning/grill-001/07-open-decisions.md)
- **Grill 002：** [00-summary.md](planning/grill-002/00-summary.md) · [技術決策](planning/grill-002/01-technical-decisions.md) · [建議架構](planning/grill-002/02-proposed-architecture.md) · [相依性矩陣](planning/grill-002/03-dependency-matrix.md) · [風險登錄](planning/grill-002/04-risk-register.md) · [發展路線圖](planning/grill-002/08-development-roadmap.md) · [Maintainer 核准](planning/grill-002/09-maintainer-approval.md)

### IV. 已核准的決策與治理
- 經 Maintainer 正式核准的決策存放於 [`.ai/adr/`](../../.ai/adr/0003-motor-musical-m0-r01.md)（唯一的營運記憶體，不以語言重複）。
- **已發布架構與 ADR：** [音樂目錄契約（ADR 0010）](architecture/catalog-contract.md) · [即時音訊強健性與 Freeplay（ADR 0012 — GRILL 005）](architecture/adr-0012-audio-freeplay.md)
