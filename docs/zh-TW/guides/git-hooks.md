> **語言：** [Français](../../fr/guides/git-hooks.md) · [Português (BR)](../../pt-BR/guides/git-hooks.md) · [English (US)](../../en-US/guides/git-hooks.md) · **繁體中文**

# 開發本機防護 — Git Hooks（Lefthook + Gitleaks）

**La Rust Piano** 使用 **Lefthook**（MIT 授權）與 **Gitleaks**（MIT 授權）作為 `git commit` 與 `git push` 之前 的本機防護。這些 hooks 補強 GitHub Actions 管線，絕不取代其強制關卡（`ADR 0002`、`ADR 0004`）。

---

## 已驗證版本

| 工具 | 固定版本 | 授權 | 建議位置（Linux / WSL） |
| --- | --- | --- | --- |
| **Lefthook** | `2.3.1`（`min_version: 2.3.1`） | MIT | `~/.local/bin/lefthook` |
| **Gitleaks** | `8.30.1` | MIT | `~/.local/bin/gitleaks` |

---

## 安裝（Linux `x86_64` — 已在 Debian/WSL2 驗證，無需 `sudo`，含 SHA256）

> Lefthook 與 Gitleaks 亦提供 macOS 與 Windows 的官方二進位（本儲存庫尚未實證驗證）。

1. 安裝 **Lefthook `v2.3.1`**：

```bash
VER="2.3.1"
ASSET="lefthook_${VER}_Linux_x86_64.gz"
TMP=$(mktemp -d)
curl -fsSL "https://github.com/evilmartians/lefthook/releases/download/v${VER}/${ASSET}" -o "$TMP/$ASSET"
curl -fsSL "https://github.com/evilmartians/lefthook/releases/download/v${VER}/lefthook_checksums.txt" -o "$TMP/checksums.txt"
(cd "$TMP" && grep "  ${ASSET}$" checksums.txt | sha256sum -c -)
gunzip -c "$TMP/$ASSET" > "$TMP/lefthook"
install -m 0755 "$TMP/lefthook" "$HOME/.local/bin/lefthook"
rm -rf "$TMP"
```

2. 安裝 **Gitleaks `v8.30.1`**：

```bash
VER="8.30.1"
ASSET="gitleaks_${VER}_linux_x64.tar.gz"
TMP=$(mktemp -d)
curl -fsSL "https://github.com/gitleaks/gitleaks/releases/download/v${VER}/${ASSET}" -o "$TMP/$ASSET"
curl -fsSL "https://github.com/gitleaks/gitleaks/releases/download/v${VER}/gitleaks_${VER}_checksums.txt" -o "$TMP/checksums.txt"
(cd "$TMP" && grep "  ${ASSET}$" checksums.txt | sha256sum -c -)
tar -xzf "$TMP/$ASSET" -C "$TMP"
install -m 0755 "$TMP/gitleaks" "$HOME/.local/bin/gitleaks"
rm -rf "$TMP"
```

3. 在儲存庫啟用 hooks：

```bash
lefthook install
```

---

## 運作方式

### `pre-commit`（嚴格 *check-only* 模式，保留 `git add -p`）

沒有任何指令會自動改寫磁碟上的檔案：Rust、Terraform、`.ai/` 與 Gitleaks 檢查檢視的
**正是 Git 索引中 staged 的內容**（`git show ":$f"` / `gitleaks protect --staged`）。

| Job | 觸發條件 | 檢查 |
| --- | --- | --- |
| `secrets-gitleaks` | 永遠 | `gitleaks protect --staged --redact --no-banner` |
| `rust-fmt-staged` | `{engine,laravel}/**/*.rs` | `scripts/check-staged-fmt.sh rust`（`rustfmt --edition 2024 --check`） |
| `terraform-fmt-staged` | `infra/terraform/**/*.tf` | `scripts/check-staged-fmt.sh terraform`（`terraform fmt -check -`） |
| `frontend-check` | `laravel/resources/**/*.{ts,tsx,js,jsx,css}` | `npm --prefix laravel run check`（`vp check`） |
| `ai-governance` | `.ai/**`、`.agents/**`、`scripts/check-ai-governance.sh` | `scripts/check-ai-governance.sh --staged` |
| `docs-i18n` | `docs/**`、`README.md`、`infra/terraform/README.md`、`scripts/check-docs-i18n.py` | `python3 scripts/check-docs-i18n.py` |

### `pre-push`（依修改區域選擇性 + Rust 快取監控）

- `engine/**`：`cargo clippy --workspace --all-targets --locked -- -D warnings` + `cargo test --workspace --locked`
- `laravel/{Cargo.toml,Cargo.lock,src/**,tests/**}`：`cargo clippy --all-targets --locked -- -D warnings`
- `laravel/{package.json,package-lock.json,tsconfig.json,resources/**}`：`npm --prefix laravel run types:check`
- `infra/terraform/**/*.tf`：`terraform -chdir=infra/terraform fmt -check -recursive`
- `.ai/**` 與 `docs/**`：`scripts/check-ai-governance.sh` 與 `python3 scripts/check-docs-i18n.py`
- **永遠（`rust-cache-advisory`，`ADR 0009`）：** `scripts/check-rust-cache.py` —— 提示性且**非阻塞**（保證 `exit 0`，即使內部錯誤或缺 Python 3），於當前 worktree 的編譯產物超過 **600 MB 十進位 SI（`600 000 000` 位元組）** 時警示。

---

## Rust 快取政策（`ADR 0009`）

- **嚴格非破壞性：** 任何 hook、儲存庫腳本或 AI 代理皆不自動刪除快取或產物。
- **可靠解析：** `cargo metadata --no-deps --offline --format-version 1` 解析當前
  worktree 的 `target_directory` 與 `build_directory`（不可用時明確回報 `PARCIAL`）。
- **尊重隔離的本機累計視圖：** `git worktree list --porcelain` 僅累加同一機器上各
  兄弟 worktree 的 `<worktree>/{engine,laravel}/target` 目錄，絕不讀取他人原始碼、
  `.env`、`.cargo/config.local.toml` 或憑證。`CARGO_HOME/{registry,git}` 與可用磁碟
  空間另行顯示，作為機器層級脈絡。
- **連結安全與明確狀態：** POSIX symlink 與 Windows 的 junctions/reparse points
  絕不被跟隨到授權範圍之外；hardlinks 與重疊根目錄去重；所有量測標記為
  `COMPLETA`、`PARCIAL`（`>=`）或 `INDISPONIVEL`。
- **安全的維護手冊（保留有用的增量快取）：**
  - 只檢視不刪除：`cargo clean --dry-run` 或 `python3 scripts/check-rust-cache.py --verbose`
  - 移除重型 profile、保留 `debug/` 與 `incremental/`：`cargo clean --release` · `cargo clean --doc`
  - 僅清理內部 crates、保留已編譯依賴：`cargo clean --workspace` · `cargo clean -p <crate>`
  - 僅在必要時完整手動清理：`cargo clean`（若外部 `build-dir` 仍被 worktree 共用則避免）
- **與 Cargo `>= 1.88` 原生 GC 的區別：** `cargo` 二進位僅對全域快取
  `$CARGO_HOME/{registry,git}` 執行原生垃圾回收（使用者可透過 `cache.auto-clean-frequency` 設定），
  與我們禁止 hooks、腳本與代理進行自動清理的政策無關。
- **跨作業系統相容（Windows、Linux、macOS）：** 以 Python 3 stdlib 實作（零外部依賴），
  在 `lefthook.yml` 中選擇 `python3` / `py -3` / `python` 直譯器。已在 Linux（Debian 13）
  實證驗證，並由 16 個合成測試（`python3 scripts/test_check_rust_cache.py`）涵蓋 Linux、
  macOS 與 Windows 模擬（NTFS junctions、不同磁碟、`CARGO_HOME`）。

### 僅保留在 GitHub Actions 的項目

`laravel/` 的 `cargo audit`、`cargo deny`、`cargo test`（臨時 PostgreSQL）、Docker 多階段建置、Hadolint、Trivy、CycloneDX SBOM 與 GHCR 發布。

---

## WSL、AGY 與 OpenCode 規則

- 永遠在 **WSL Debian** 中執行 `lefthook install`、`git commit` 與 `git push`
  （不要將 Windows 的 `git.exe` 與 WSL hooks 混用）。
- `lefthook.yml` 已啟用 `no_tty: true`，確保對 **AGY** 與 **OpenCode** 而言輸出
  確定且可讀。
- **絕不使用 `--no-verify`**：失敗時修正根本原因後重新提交。
