> **Langue :** **Français** · [Português (BR)](../../pt-BR/architecture/catalog-contract.md) · [English (US)](../../en-US/architecture/catalog-contract.md) · [繁體中文](../../zh-TW/architecture/catalog-contract.md)

# Contrat de Fondation du Catalogue Musical (`laravel/`)

- **Décision de référence :** [ADR 0010](../../../.ai/adr/0010-fundacao-catalogo-musical-laravel.md) (`DP-01` à `DP-05`), [ADR 0006](../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md) (`DEC-03`, `DEC-04`), [ADR 0007](../../../.ai/adr/0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md).
- **Portée :** Fondation du catalogue en lecture seule dans `laravel/`. `SessionFact` est différé jusqu'à l'alignement formel avec `engine/` (`DP-02`).

---

## 1. Modèle de Domaine et Persistance

Le schéma est défini par des migrations *forward-only* portables (`laravel/database/migrations/`), compatibles **SQLite** (développement local et tests sur Berrio) et **PostgreSQL** (CI et production) (`DP-01`).

### 1.1 `songs` (Composition musicale)
- **Identité :** `id`, `slug` (unique), `title`, `composer`, `arranger`, `catalog_ref`.
- **Classification :** `difficulty_tier` (`1..=5`, `DP-04`), `default_bpm` (`> 0`), `time_signature`, `key_signature`, `duration_ms` (`>= 0`), `has_left_hand`, `has_right_hand`.
- **Cycle de vie :** `status` (`draft | published | archived`), `published_at`.
- **Licence de la composition :** `composition_license_spdx` (`CC0-1.0` ou `PDM-1.0`), `composition_source_name`, `composition_source_url`, `composition_attribution`, `manifest_version`, `license_verified_at`.

### 1.2 `midi_assets` (Fichier MIDI associé)
- **Clé double (`ADR 0007`) :** `file_sha256` (64 hex minuscules, unique) + `chart_fingerprint` (64 hex minuscules, indexé) + `fingerprint_version` (`>= 1`). L'algorithme canonique de `chart_fingerprint` n'est pas anticipé dans cette fondation.
- **Intégrité et limites :** `file_size_bytes` (`1..=1_048_576`, plafond défensif de 1 Mio), `smf_format` (`0 | 1`), `ticks_per_quarter` (`> 0`), `track_count` (`> 0`), `note_count` (`>= 0`), `storage_disk` (`catalog`), `storage_key` (chemin relatif contrôlé, jamais exposé par l'API).
- **Actif primaire unique :** `is_primary` protégé par l'index unique partiel `midi_assets_song_primary_unique` (`WHERE is_primary = TRUE`, SQLite et PostgreSQL) et par la transaction `promote_primary_asset`.
- **Preuve de licence indépendante du fichier MIDI (`DP-05`) :** `midi_license_spdx` (`CC0-1.0` ou `PDM-1.0`), `midi_source_name`, `midi_source_url`, `midi_attribution`, `midi_license_verified_at`.

---

## 2. Manifeste de Licence (`DP-05`)

Le manifeste versionné réside dans `laravel/database/catalog/manifest.json` (`schema_version: 1`, `allowed_licenses: ["CC0-1.0", "PDM-1.0"]`). La validation vérifie pour chaque entrée :
- l'unicité de `slug` et `file_sha256`,
- `difficulty_tier` dans `1..=5`,
- exactement **1** actif primaire par morceau,
- une licence DP/CC0 valide pour la composition **et** une preuve de licence DP/CC0 indépendante pour chaque fichier MIDI,
- un `storage_key` relatif sûr (rejet de `/`, `..`, `\`, `:`).

---

## 3. Contrats API REST (`/api/v1/catalog/...`)

Les endpoints existants (`/up`, `/api/version`, `/`) restent inchangés.

| Méthode et Route | Comportement |
|---|---|
| `GET /api/v1/catalog/songs` | Liste paginée déterministe (`published_at DESC, id DESC`) des morceaux publiés. Filtres tolérants (`#[laravel::query]`) : `q`, `composer`, `difficulty` (`1..=5`), `license` (`CC0-1.0 \| PDM-1.0`), `per_page` (`1..=100`, défaut `20`). |
| `GET /api/v1/catalog/songs/{slug}` | Détail d'un morceau publié avec licences de composition et de fichier MIDI, `primary_asset` et `assets` (sans `storage_key`). Retourne `404` pour les brouillons, archives ou morceaux sans actif primaire. |
| `GET /api/v1/catalog/songs/{slug}/midi` | Téléchargement du fichier `.mid` primaire (`Content-Type: audio/midi`). Vérifie l'en-tête SMF, la taille et le SHA-256 avant envoi (*fail-closed*). Émet `ETag`, `X-Content-SHA256`, `X-Chart-Fingerprint`, `X-Fingerprint-Version` et supporte `If-None-Match` (`304`). |
| `GET /api/v1/catalog/manifest` | Manifeste JSON compact trié par `slug ASC, id ASC` pour la synchronisation hors ligne incrémentale du client desktop. |

---

## 4. Éléments Réservés aux Étapes Suivantes

- `SessionFact` *append-only* (`accuracy_bps` `0..=10000`, `POST /api/v1/sessions/facts`) après alignement formel avec `engine/` (`DP-02`, `DP-04`).
- Définition commune de l'algorithme canonique de `chart_fingerprint` avec `engine/` (M3/M4).
- Curation des fichiers `.mid` réels DP/CC0 et gate CI dédié (M4).
