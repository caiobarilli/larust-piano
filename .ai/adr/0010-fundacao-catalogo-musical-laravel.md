# ADR 0010 — Fundação do Catálogo Musical (`laravel/`)

- **Status:** Aprovado (DP-01 a DP-05)
- **Data:** 2026-12-08
- **Decisor:** Maintainer
- **Autor:** Laurent — L'Architecte du Logiciel

## Contexto

Com base nas diretrizes `DEC-03` (ativos DP/CC0 validados por manifesto), `DEC-04` (persistência local-first em SQLite 3 WAL no desktop e `laravel/` como distribuidor de catálogo DP/CC0 + receptor *append-only* unidirecional de `SessionFact`, sem upload de `.mid` do usuário nem caminhos locais) e `ADR 0007` (chave dupla `file_sha256` + `chart_fingerprint`), tornou-se necessário estabelecer a fundação de persistência, validação e APIs do catálogo musical em `laravel/`.

## Decisão

1. **DP-01 — Persistência dupla SQLite (local) + PostgreSQL (CI/produção):** Habilitar `database-sqlite` junto a `database-postgres` em `laravel/Cargo.toml` e registrar ambas as conexões em `laravel/src/config/database.rs`. O schema usa exclusivamente migrações *forward-only* portáveis em `laravel/database/migrations/`. Em `laravel/src/testing.rs`, o ambiente local sem `DATABASE_URL` utiliza SQLite, enquanto o CI continua executando a suíte integral em `postgres:18-alpine`.
2. **DP-02 — Adiamento de `SessionFact`:** A tabela, o modelo e o endpoint `POST /api/v1/sessions/facts` ficam explicitamente adiados até o alinhamento formal de DTO e semântica com o `engine/` (OpenCode).
3. **DP-03 — Remoção de features ociosas (`redis`, `sqs`):** Comprovada a ausência de uso no scaffold existente (`cargo test` verde), removidas de `laravel/Cargo.toml` para reduzir tempo de build e consumo de disco.
4. **DP-04 — Escalas de domínio:** `difficulty_tier` tipado e restrito a `1..=5` (`CHECK` no banco e validação na API/manifesto). `accuracy_bps` (`0..=10000`, basis points inteiros) fica reservado para o futuro contrato de `SessionFact`.
5. **DP-05 — Manifesto e prova independente de licença por arquivo MIDI:** O manifesto versionado reside em `laravel/database/catalog/manifest.json`. Além da licença da composição musical (`songs.composition_license_spdx`), cada arquivo MIDI (`midi_assets.midi_license_spdx`) exige comprovação independente na allow-list estrita `CC0-1.0` / `PDM-1.0` e metadados de proveniência (`midi_source_name`).
6. **Integridade, ativo primário único e fronteira com `engine/`:**
   - Chave dupla preservada (`file_sha256` único + `chart_fingerprint` indexado + `fingerprint_version`), sem antecipar o algoritmo de cálculo de `chart_fingerprint` (escopo coordenado com `engine/`).
   - Unicidade do ativo primário por música garantida simultaneamente no banco (`CREATE UNIQUE INDEX midi_assets_song_primary_unique ON midi_assets (song_id) WHERE is_primary = TRUE`, válido em PostgreSQL e SQLite) e em transação na ação `promote_primary_asset`.
   - Entrega de MIDI (`GET /api/v1/catalog/songs/{slug}/midi`) verifica integridade (cabeçalho SMF, teto defensivo de 1 MiB e SHA-256) antes de responder (*fail-closed*), emitindo `ETag`, `X-Content-SHA256`, `X-Chart-Fingerprint` e suporte a `If-None-Match` (`304`).
   - **Adendo Criptográfico (Rodada 2):** A implementação própria de SHA-256 em `laravel/src/support/sha256.rs` foi substituída pela crate auditada **`sha2 = "0.11"`** (RustCrypto, resolvida em `0.11.3`, `MIT OR Apache-2.0`, já presente no `laravel/Cargo.lock` sem novas dependências transitivas), preservando as assinaturas públicas (`sha256_hex`, `sha256_bytes`), a codificação hexadecimal em `std` e os vetores NIST FIPS 180-4.
   - Endpoints existentes (`/up`, `/api/version`, `/`) preservados integralmente.

## Consequências

- `laravel/` passa a oferecer a fundação de APIs de leitura do catálogo (`/api/v1/catalog/songs`, `/api/v1/catalog/songs/{slug}`, `/api/v1/catalog/songs/{slug}/midi`, `/api/v1/catalog/manifest`) com paginação determinística e proteção contra vazamento de rascunhos ou caminhos internos (`storage_key`).
- Nenhum `.mid` de terceiros é incluído nesta fundação; testes usam fixtures SMF sintéticas e `storage::fake("catalog")`.
- Mudanças futuras em `SessionFact`, algoritmo `chart_fingerprint` e gate de CI de repertório real serão coordenadas entre `laravel/` e `engine/` sob aprovação do Maintainer.

## Fontes

- [Contrato do Catálogo (fr)](../../docs/fr/architecture/catalog-contract.md)
- [ADR 0006](0006-arquitetura-ui-sintese-e-persistencia-grill-003.md), [ADR 0007](0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md)
- `laravel/database/catalog/manifest.json`, `laravel/src/models/song.rs`, `laravel/src/models/midi_asset.rs`
