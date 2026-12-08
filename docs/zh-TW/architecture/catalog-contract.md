> **語言：** [Français](../../fr/architecture/catalog-contract.md) · [Português (BR)](../../pt-BR/architecture/catalog-contract.md) · [English (US)](../../en-US/architecture/catalog-contract.md) · **繁體中文**

# 音樂曲目目錄基礎契約（`laravel/`）

- **參考決策：** [ADR 0010](../../../.ai/adr/0010-fundacao-catalogo-musical-laravel.md)（`DP-01` 至 `DP-05`）、[ADR 0006](../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md)（`DEC-03`、`DEC-04`）、[ADR 0007](../../../.ai/adr/0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md)。
- **範圍：** `laravel/` 內唯讀的目錄基礎。`SessionFact` 延後至與 `engine/` 正式對齊（`DP-02`）。

---

## 1. 領域模型與持久化

Schema 由可攜式 *forward-only* 遷移（`laravel/database/migrations/`）定義，相容 **SQLite**（本機開發與 Berrio 上的測試）與 **PostgreSQL**（CI 與正式環境）（`DP-01`）。

### 1.1 `songs`（音樂作品）
- **識別：** `id`、`slug`（唯一）、`title`、`composer`、`arranger`、`catalog_ref`。
- **分類：** `difficulty_tier`（`1..=5`，`DP-04`）、`default_bpm`（`> 0`）、`time_signature`、`key_signature`、`duration_ms`（`>= 0`）、`has_left_hand`、`has_right_hand`。
- **生命週期：** `status`（`draft | published | archived`）、`published_at`。
- **作品授權：** `composition_license_spdx`（`CC0-1.0` 或 `PDM-1.0`）、`composition_source_name`、`composition_source_url`、`composition_attribution`、`manifest_version`、`license_verified_at`。

### 1.2 `midi_assets`（關聯的 MIDI 檔案）
- **雙重鍵（`ADR 0007`）：** `file_sha256`（64 位小寫十六進位，唯一）+ `chart_fingerprint`（64 位小寫十六進位，已索引）+ `fingerprint_version`（`>= 1`）。`chart_fingerprint` 的標準演算法在本基礎階段不做預設。
- **完整性與上限：** `file_size_bytes`（`1..=1_048_576`，防禦性上限 1 MiB）、`smf_format`（`0 | 1`）、`ticks_per_quarter`（`> 0`）、`track_count`（`> 0`）、`note_count`（`>= 0`）、`storage_disk`（`catalog`）、`storage_key`（受控的相對路徑，絕不透過 API 公開）。
- **唯一主要資產：** `is_primary` 由部分唯一索引 `midi_assets_song_primary_unique`（`WHERE is_primary = TRUE`，SQLite 與 PostgreSQL）以及交易 `promote_primary_asset` 保護。
- **獨立於 MIDI 檔案的授權證明（`DP-05`）：** `midi_license_spdx`（`CC0-1.0` 或 `PDM-1.0`）、`midi_source_name`、`midi_source_url`、`midi_attribution`、`midi_license_verified_at`。

---

## 2. 授權清單（`DP-05`）

版本化清單存放於 `laravel/database/catalog/manifest.json`（`schema_version: 1`、`allowed_licenses: ["CC0-1.0", "PDM-1.0"]`）。驗證程序對每一筆紀錄檢查：
- `slug` 與 `file_sha256` 的唯一性，
- `difficulty_tier` 落於 `1..=5`,
- 每首曲目**恰好 1** 個主要資產,
- 針對作品的有效 DP/CC0 授權**以及**每個 MIDI 檔案獨立的 DP/CC0 授權證明,
- 安全的相對 `storage_key`（拒絕 `/`、`..`、`\`、`:`）。

---

## 3. REST API 契約（`/api/v1/catalog/...`）

既有端點（`/up`、`/api/version`、`/`）維持不變。

| 方法與路由 | 行為 |
|---|---|
| `GET /api/v1/catalog/songs` | 已發布曲目的確定性分頁清單（`published_at DESC, id DESC`）。寬鬆篩選（`#[laravel::query]`）：`q`、`composer`、`difficulty`（`1..=5`）、`license`（`CC0-1.0 \| PDM-1.0`）、`per_page`（`1..=100`，預設 `20`）。 |
| `GET /api/v1/catalog/songs/{slug}` | 已發布曲目詳情，含作品與 MIDI 檔案授權、`primary_asset` 與 `assets`（不含 `storage_key`）。草稿、封存或無主要資產的曲目回傳 `404`。 |
| `GET /api/v1/catalog/songs/{slug}/midi` | 下載主要 `.mid` 檔案（`Content-Type: audio/midi`）。送出前驗證 SMF 標頭、大小與 SHA-256（*fail-closed*）。發出 `ETag`、`X-Content-SHA256`、`X-Chart-Fingerprint`、`X-Fingerprint-Version` 並支援 `If-None-Match`（`304`）。 |
| `GET /api/v1/catalog/manifest` | 以 `slug ASC, id ASC` 排序的精簡 JSON 清單，供桌面用戶端增量離線同步。 |

---

## 4. 保留給後續階段的项目

- *append-only* 的 `SessionFact`（`accuracy_bps` `0..=10000`，`POST /api/v1/sessions/facts`），待與 `engine/` 正式對齊後（`DP-02`、`DP-04`）。
- 與 `engine/` 共同定義 `chart_fingerprint` 的標準演算法（M3/M4）。
- 實際 DP/CC0 `.mid` 檔案的策展與專屬 CI 關卡（M4）。
