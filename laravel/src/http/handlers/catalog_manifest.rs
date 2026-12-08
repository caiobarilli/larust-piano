use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::Song;
use crate::support::catalog::{ALLOWED_LICENSES, is_allowed_license, matches_etag_header};
use crate::support::sha256::sha256_hex;

#[derive(Debug, Serialize)]
pub struct CatalogManifestResponse {
    pub schema_version: u32,
    pub allowed_licenses: &'static [&'static str],
    pub count: usize,
    pub songs: Vec<CatalogManifestItem>,
}

#[derive(Debug, Serialize)]
pub struct CatalogManifestItem {
    pub slug: String,
    pub title: String,
    pub composer: String,
    pub difficulty_tier: i16,
    pub manifest_version: String,
    pub composition_license_spdx: String,
    pub midi_license_spdx: String,
    pub file_sha256: String,
    pub chart_fingerprint: String,
    pub fingerprint_version: i16,
    pub file_size_bytes: i64,
    pub updated_at: Timestamp,
}

pub async fn show(request: Request) -> laravel::Result<Response> {
    let songs = Song::query()
        .with(Song::midi_assets)
        .filter(Song::status.eq("published") & Song::published_at.is_not_null())
        .order_by(Song::slug.asc())
        .order_by(Song::id.asc())
        .get()
        .await?;

    let items: Vec<CatalogManifestItem> = songs
        .into_iter()
        .filter_map(|song| {
            if !is_allowed_license(&song.composition_license_spdx) {
                return None;
            }

            let assets = song.midi_assets.try_loaded()?;
            let primary = assets
                .iter()
                .find(|asset| asset.is_primary && is_allowed_license(&asset.midi_license_spdx))?;

            Some(CatalogManifestItem {
                slug: song.slug,
                title: song.title,
                composer: song.composer,
                difficulty_tier: song.difficulty_tier,
                manifest_version: song.manifest_version,
                composition_license_spdx: song.composition_license_spdx,
                midi_license_spdx: primary.midi_license_spdx.clone(),
                file_sha256: primary.file_sha256.clone(),
                chart_fingerprint: primary.chart_fingerprint.clone(),
                fingerprint_version: primary.fingerprint_version,
                file_size_bytes: primary.file_size_bytes,
                updated_at: song.updated_at,
            })
        })
        .collect();

    let count = items.len();
    let payload = CatalogManifestResponse {
        schema_version: 1,
        allowed_licenses: ALLOWED_LICENSES,
        count,
        songs: items,
    };

    let body = serde_json::to_vec(&payload).map_err(laravel::Error::from)?;
    let content_sha256 = sha256_hex(&body);
    let etag = format!("\"{content_sha256}\"");
    let cache_control = "public, max-age=300, must-revalidate".to_string();

    if matches_etag_header(request.header("if-none-match"), &etag) {
        return Ok(StatusCode::NOT_MODIFIED
            .with_headers([
                ("etag", etag),
                ("x-content-sha256", content_sha256),
                ("cache-control", cache_control),
            ])
            .into_response());
    }

    Ok(body
        .with_headers([
            ("content-type", "application/json".to_string()),
            ("etag", etag),
            ("x-content-sha256", content_sha256),
            ("cache-control", cache_control),
        ])
        .into_response())
}
