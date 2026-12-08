> **Idioma:** [Français](../../fr/architecture/catalog-contract.md) · **Português (BR)** · [English (US)](../../en-US/architecture/catalog-contract.md) · [繁體中文](../../zh-TW/architecture/catalog-contract.md)

# Contrato de Fundação do Catálogo Musical (`laravel/`)

- **Decisão de referência:** [ADR 0010](../../../.ai/adr/0010-fundacao-catalogo-musical-laravel.md) (`DP-01` a `DP-05`), [ADR 0006](../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md) (`DEC-03`, `DEC-04`), [ADR 0007](../../../.ai/adr/0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md).
- **Escopo:** Fundação do catálogo somente leitura em `laravel/`. `SessionFact` fica adiado até o alinhamento formal com `engine/` (`DP-02`).

---

## 1. Modelo de Domínio e Persistência

O schema é definido por migrações *forward-only* portáveis (`laravel/database/migrations/`), compatíveis com **SQLite** (desenvolvimento local e testes na Berrio) e **PostgreSQL** (CI e produção) (`DP-01`).

### 1.1 `songs` (Composição musical)
- **Identidade:** `id`, `slug` (único), `title`, `composer`, `arranger`, `catalog_ref`.
- **Classificação:** `difficulty_tier` (`1..=5`, `DP-04`), `default_bpm` (`> 0`), `time_signature`, `key_signature`, `duration_ms` (`>= 0`), `has_left_hand`, `has_right_hand`.
- **Ciclo de vida:** `status` (`draft | published | archived`), `published_at`.
- **Licença da composição:** `composition_license_spdx` (`CC0-1.0` ou `PDM-1.0`), `composition_source_name`, `composition_source_url`, `composition_attribution`, `manifest_version`, `license_verified_at`.

### 1.2 `midi_assets` (Arquivo MIDI associado)
- **Chave dupla (`ADR 0007`):** `file_sha256` (64 hex minúsculos, único) + `chart_fingerprint` (64 hex minúsculos, indexado) + `fingerprint_version` (`>= 1`). O algoritmo canônico de `chart_fingerprint` não é antecipado nesta fundação.
- **Integridade e limites:** `file_size_bytes` (`1..=1_048_576`, teto defensivo de 1 MiB), `smf_format` (`0 | 1`), `ticks_per_quarter` (`> 0`), `track_count` (`> 0`), `note_count` (`>= 0`), `storage_disk` (`catalog`), `storage_key` (caminho relativo controlado, nunca exposto pela API).
- **Ativo primário único:** `is_primary` protegido pelo índice único parcial `midi_assets_song_primary_unique` (`WHERE is_primary = TRUE`, SQLite e PostgreSQL) e pela transação `promote_primary_asset`.
- **Comprovação independente de licença do arquivo MIDI (`DP-05`):** `midi_license_spdx` (`CC0-1.0` ou `PDM-1.0`), `midi_source_name`, `midi_source_url`, `midi_attribution`, `midi_license_verified_at`.

---

## 2. Manifesto de Licenciamento (`DP-05`)

O manifesto versionado reside em `laravel/database/catalog/manifest.json` (`schema_version: 1`, `allowed_licenses: ["CC0-1.0", "PDM-1.0"]`). A validação verifica para cada entrada:
- unicidade de `slug` e `file_sha256`,
- `difficulty_tier` em `1..=5`,
- exatamente **1** ativo primário por música,
- licença DP/CC0 válida para a composição **e** comprovação independente de licença DP/CC0 para cada arquivo MIDI,
- `storage_key` relativo seguro (rejeição de `/`, `..`, `\`, `:`).

---

## 3. Contratos da API REST (`/api/v1/catalog/...`)

Os endpoints existentes (`/up`, `/api/version`, `/`) permanecem inalterados.

| Método e Rota | Comportamento |
|---|---|
| `GET /api/v1/catalog/songs` | Lista paginada determinística (`published_at DESC, id DESC`) de músicas publicadas. Filtros lenientes (`#[laravel::query]`): `q`, `composer`, `difficulty` (`1..=5`), `license` (`CC0-1.0 \| PDM-1.0`), `per_page` (`1..=100`, padrão `20`). |
| `GET /api/v1/catalog/songs/{slug}` | Detalhe de uma música publicada com licenças da composição e do arquivo MIDI, `primary_asset` e `assets` (sem `storage_key`). Retorna `404` para rascunhos, arquivadas ou músicas sem ativo primário. |
| `GET /api/v1/catalog/songs/{slug}/midi` | Download do arquivo `.mid` primário (`Content-Type: audio/midi`). Verifica cabeçalho SMF, tamanho e SHA-256 antes do envio (*fail-closed*). Emite `ETag`, `X-Content-SHA256`, `X-Chart-Fingerprint`, `X-Fingerprint-Version` e suporta `If-None-Match` (`304`). |
| `GET /api/v1/catalog/manifest` | Manifesto JSON compacto ordenado por `slug ASC, id ASC` para sincronização offline incremental do cliente desktop. |

---

## 4. Itens Reservados para Rodadas Posteriores

- `SessionFact` *append-only* (`accuracy_bps` `0..=10000`, `POST /api/v1/sessions/facts`) após alinhamento formal com `engine/` (`DP-02`, `DP-04`).
- Definição conjunta do algoritmo canônico de `chart_fingerprint` com `engine/` (M3/M4).
- Curadoria de arquivos `.mid` reais DP/CC0 e gate de CI dedicado (M4).
