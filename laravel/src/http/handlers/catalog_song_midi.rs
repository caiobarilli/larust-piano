use laravel::prelude::*;
use laravel::storage::{self, NotFound};

use crate::actions::catalog::verify_midi_bytes;
use crate::models::{MidiAsset, Song};
use crate::support::catalog::{is_allowed_license, is_safe_storage_key, is_valid_sha256_hex};

pub async fn show(Params(slug): Params<String>, request: Request) -> laravel::Result<Response> {
    let is_published = Song::status.eq("published") & Song::published_at.is_not_null();
    let query = Song::query().filter(Song::slug.eq(&slug) & is_published);
    let song = query.first().await?.or_abort(404)?;

    let asset = MidiAsset::query()
        .filter(MidiAsset::song_id.eq(song.id) & MidiAsset::is_primary.eq(true))
        .first()
        .await?
        .or_abort(404)?;

    if !is_safe_storage_key(&asset.storage_key)
        || !is_valid_sha256_hex(&asset.file_sha256)
        || !is_allowed_license(&asset.midi_license_spdx)
    {
        return Err(laravel::abort(500));
    }

    let etag = format!("\"{}\"", asset.file_sha256);
    let fp_ver = asset.fingerprint_version.to_string();
    if matches_etag(&request, &etag) {
        return Ok(StatusCode::NOT_MODIFIED
            .with_headers([
                ("etag", etag),
                ("x-content-sha256", asset.file_sha256),
                ("x-chart-fingerprint", asset.chart_fingerprint),
                ("x-fingerprint-version", fp_ver),
            ])
            .into_response());
    }

    let disk = storage::disk(&asset.storage_disk)?;
    let bytes = match disk.get(&asset.storage_key).await {
        Ok(bytes) => bytes,
        Err(error) if error.is::<NotFound>() => return Err(laravel::abort(404)),
        Err(error) => return Err(error),
    };

    if verify_midi_bytes(&bytes, &asset.file_sha256).is_err() {
        return Err(laravel::abort(500));
    }

    let disposition = format!("attachment; filename=\"{}.mid\"", song.slug);
    let cache_control = "public, max-age=3600, must-revalidate".to_string();

    Ok(bytes
        .with_headers([
            ("content-type", "audio/midi".to_string()),
            ("content-disposition", disposition),
            ("etag", etag),
            ("x-content-sha256", asset.file_sha256),
            ("x-chart-fingerprint", asset.chart_fingerprint),
            ("x-fingerprint-version", fp_ver),
            ("cache-control", cache_control),
        ])
        .into_response())
}

fn matches_etag(request: &Request, expected_etag: &str) -> bool {
    let Some(header_value) = request.header("if-none-match") else {
        return false;
    };

    header_value.split(',').any(|candidate| {
        let trimmed = candidate.trim();
        let weak_match = trimmed.strip_prefix("W/") == Some(expected_etag);
        trimmed == "*" || trimmed == expected_etag || weak_match
    })
}
