> **Language:** [Français](../../fr/architecture/catalog-contract.md) · [Português (BR)](../../pt-BR/architecture/catalog-contract.md) · **English (US)** · [繁體中文](../../zh-TW/architecture/catalog-contract.md)

# Musical Catalog Foundation Contract (`laravel/`)

- **Reference decisions:** [ADR 0010](../../../.ai/adr/0010-fundacao-catalogo-musical-laravel.md) (`DP-01` through `DP-05`), [ADR 0006](../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md) (`DEC-03`, `DEC-04`), [ADR 0007](../../../.ai/adr/0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md).
- **Scope:** Read-only musical catalog foundation in `laravel/`. `SessionFact` is deferred until formal alignment with `engine/` (`DP-02`).

---

## 1. Domain Model and Persistence

The schema is defined through portable forward-only migrations (`laravel/database/migrations/`), compatible with both **SQLite** (local development and tests on Berrio) and **PostgreSQL** (CI and production) (`DP-01`).

### 1.1 `songs` (Musical composition)
- **Identity:** `id`, `slug` (unique), `title`, `composer`, `arranger`, `catalog_ref`.
- **Classification:** `difficulty_tier` (`1..=5`, `DP-04`), `default_bpm` (`> 0`), `time_signature`, `key_signature`, `duration_ms` (`>= 0`), `has_left_hand`, `has_right_hand`.
- **Lifecycle:** `status` (`draft | published | archived`), `published_at`.
- **Composition licensing:** `composition_license_spdx` (`CC0-1.0` or `PDM-1.0`), `composition_source_name`, `composition_source_url`, `composition_attribution`, `manifest_version`, `license_verified_at`.

### 1.2 `midi_assets` (Associated MIDI file)
- **Dual identity (`ADR 0007`):** `file_sha256` (64 lowercase hex, unique) + `chart_fingerprint` (64 lowercase hex, indexed) + `fingerprint_version` (`>= 1`). The canonical `chart_fingerprint` algorithm is not anticipated in this foundation.
- **Integrity and bounds:** `file_size_bytes` (`1..=1_048_576`, 1 MiB defensive cap), `smf_format` (`0 | 1`), `ticks_per_quarter` (`> 0`), `track_count` (`> 0`), `note_count` (`>= 0`), `storage_disk` (`catalog`), `storage_key` (controlled relative path, never exposed by the API).
- **Single primary asset:** `is_primary` enforced by the partial unique index `midi_assets_song_primary_unique` (`WHERE is_primary = TRUE`, SQLite and PostgreSQL) and the `promote_primary_asset` transaction.
- **Independent MIDI file license proof (`DP-05`):** `midi_license_spdx` (`CC0-1.0` or `PDM-1.0`), `midi_source_name`, `midi_source_url`, `midi_attribution`, `midi_license_verified_at`.

---

## 2. License Manifest (`DP-05`)

The versioned manifest lives at `laravel/database/catalog/manifest.json` (`schema_version: 1`, `allowed_licenses: ["CC0-1.0", "PDM-1.0"]`). Validation enforces for every entry:
- unique `slug` and `file_sha256`,
- `difficulty_tier` within `1..=5`,
- exactly **1** primary asset per song,
- valid DP/CC0 license for the composition **and** independent DP/CC0 license proof for every MIDI file,
- safe relative `storage_key` (rejecting `/`, `..`, `\`, `:`).

---

## 3. REST API Contracts (`/api/v1/catalog/...`)

Existing endpoints (`/up`, `/api/version`, `/`) remain untouched.

| Method & Route | Behavior |
|---|---|
| `GET /api/v1/catalog/songs` | Deterministically paginated list (`published_at DESC, id DESC`) of published songs. Lenient filters (`#[laravel::query]`): `q`, `composer`, `difficulty` (`1..=5`), `license` (`CC0-1.0 \| PDM-1.0`), `per_page` (`1..=100`, default `20`). |
| `GET /api/v1/catalog/songs/{slug}` | Detail of a published song with composition and MIDI file licenses, `primary_asset`, and `assets` (without `storage_key`). Returns `404` for drafts, archived songs, or songs without a primary asset. |
| `GET /api/v1/catalog/songs/{slug}/midi` | Downloads the primary `.mid` file (`Content-Type: audio/midi`). Verifies SMF header, size, and SHA-256 before serving (*fail-closed*). Emits `ETag`, `X-Content-SHA256`, `X-Chart-Fingerprint`, `X-Fingerprint-Version`, and supports `If-None-Match` (`304`). |
| `GET /api/v1/catalog/manifest` | Compact JSON manifest ordered by `slug ASC, id ASC` for incremental offline sync by the desktop client. |

---

## 4. Reserved for Subsequent Rounds

- Append-only `SessionFact` (`accuracy_bps` `0..=10000`, `POST /api/v1/sessions/facts`) after formal alignment with `engine/` (`DP-02`, `DP-04`).
- Joint definition of the canonical `chart_fingerprint` algorithm with `engine/` (M3/M4).
- Curation of real DP/CC0 `.mid` files and dedicated CI gate (M4).
