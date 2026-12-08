use std::collections::HashSet;
use std::path::Path;

use laravel::db;
use laravel::model::update;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::models::MidiAsset;
use crate::support::catalog::{MAX_DIFFICULTY_TIER, MAX_MIDI_BYTES, MIN_DIFFICULTY_TIER};
use crate::support::catalog::{has_valid_smf_header, is_allowed_license};
use crate::support::catalog::{is_safe_storage_key, is_valid_sha256_hex};
use crate::support::sha256::sha256_hex;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CatalogManifest {
    pub schema_version: u32,
    pub manifest_version: String,
    pub allowed_licenses: Vec<String>,
    pub songs: Vec<ManifestSongEntry>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ManifestSongEntry {
    pub slug: String,
    pub title: String,
    pub composer: String,
    pub arranger: Option<String>,
    pub catalog_ref: Option<String>,
    pub difficulty_tier: i16,
    pub default_bpm: i32,
    pub time_signature: String,
    pub key_signature: Option<String>,
    pub duration_ms: i64,
    pub has_left_hand: bool,
    pub has_right_hand: bool,
    pub composition_license_spdx: String,
    pub composition_source_name: String,
    pub composition_source_url: Option<String>,
    pub composition_attribution: Option<String>,
    pub assets: Vec<ManifestMidiAssetEntry>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ManifestMidiAssetEntry {
    pub file_sha256: String,
    pub chart_fingerprint: String,
    pub fingerprint_version: i16,
    pub file_size_bytes: i64,
    pub smf_format: i16,
    pub ticks_per_quarter: i32,
    pub track_count: i16,
    pub note_count: i32,
    pub storage_key: String,
    pub is_primary: bool,
    pub midi_license_spdx: String,
    pub midi_source_name: String,
    pub midi_source_url: Option<String>,
    pub midi_attribution: Option<String>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CatalogIntegrityError {
    #[error("MIDI file is empty")]
    EmptyFile,
    #[error("MIDI file exceeds defensive size limit of {MAX_MIDI_BYTES} bytes")]
    FileTooLarge,
    #[error("MIDI file does not contain a valid Standard MIDI File header")]
    InvalidSmfHeader,
    #[error("MIDI file SHA-256 mismatch (expected {expected}, got {actual})")]
    Sha256Mismatch { expected: String, actual: String },
}

pub fn load_manifest_file(path: &Path) -> Result<CatalogManifest, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|err| format!("failed to read catalog manifest {}: {err}", path.display()))?;
    let parsed = serde_json::from_str(&raw);
    parsed.map_err(|err| format!("failed to parse catalog manifest {}: {err}", path.display()))
}

pub fn validate_manifest(manifest: &CatalogManifest) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();

    if manifest.schema_version != 1 {
        errors.push(format!(
            "unsupported manifest schema_version: {} (expected 1)",
            manifest.schema_version
        ));
    }

    if manifest.manifest_version.trim().is_empty() {
        errors.push("manifest_version must not be empty".to_string());
    }

    let licenses = &manifest.allowed_licenses;
    let has_disallowed = licenses.iter().any(|spdx| !is_allowed_license(spdx));
    if licenses.is_empty() || has_disallowed {
        errors.push("allowed_licenses must contain only CC0-1.0 and/or PDM-1.0".to_string());
    }

    let mut seen_slugs = HashSet::new();
    let mut seen_hashes = HashSet::new();

    for (idx, song) in manifest.songs.iter().enumerate() {
        validate_song_entry(idx, song, &mut seen_slugs, &mut seen_hashes, &mut errors);
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

pub fn verify_midi_bytes(bytes: &[u8], expected_sha256: &str) -> Result<(), CatalogIntegrityError> {
    if bytes.is_empty() {
        return Err(CatalogIntegrityError::EmptyFile);
    }
    if bytes.len() > MAX_MIDI_BYTES {
        return Err(CatalogIntegrityError::FileTooLarge);
    }
    if !has_valid_smf_header(bytes) {
        return Err(CatalogIntegrityError::InvalidSmfHeader);
    }

    let actual = sha256_hex(bytes);
    if actual != expected_sha256 {
        return Err(CatalogIntegrityError::Sha256Mismatch {
            expected: expected_sha256.to_string(),
            actual,
        });
    }

    Ok(())
}

pub async fn promote_primary_asset(song_id: u64, asset_id: u64) -> laravel::Result<MidiAsset> {
    db::transaction(async |_| {
        let mut target = MidiAsset::query()
            .filter(MidiAsset::id.eq(asset_id) & MidiAsset::song_id.eq(song_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        let same_song = MidiAsset::song_id.eq(song_id) & MidiAsset::is_primary.eq(true);
        let other_primary = same_song & MidiAsset::id.ne(asset_id);
        let current_primaries = MidiAsset::query().filter(other_primary).get().await?;

        for mut asset in current_primaries {
            update!(asset { is_primary: false }).await?;
        }

        if !target.is_primary {
            update!(target { is_primary: true }).await?;
        }

        Ok(target)
    })
    .await
}

fn validate_song_entry(
    idx: usize,
    song: &ManifestSongEntry,
    seen_slugs: &mut HashSet<String>,
    seen_hashes: &mut HashSet<String>,
    errors: &mut Vec<String>,
) {
    let label = format!("songs[{idx}] ({})", song.slug);

    if song.slug.trim().is_empty() {
        errors.push(format!("{label}: slug must not be empty"));
    } else if !seen_slugs.insert(song.slug.clone()) {
        errors.push(format!("{label}: duplicate slug"));
    }

    if song.title.trim().is_empty() {
        errors.push(format!("{label}: title must not be empty"));
    }

    if song.composer.trim().is_empty() {
        errors.push(format!("{label}: composer must not be empty"));
    }

    if !(MIN_DIFFICULTY_TIER..=MAX_DIFFICULTY_TIER).contains(&song.difficulty_tier) {
        errors.push(format!(
            "{label}: difficulty_tier {} out of range ({MIN_DIFFICULTY_TIER}..={MAX_DIFFICULTY_TIER})",
            song.difficulty_tier
        ));
    }

    if song.default_bpm <= 0 {
        errors.push(format!("{label}: default_bpm must be positive"));
    }

    if song.duration_ms < 0 {
        errors.push(format!("{label}: duration_ms must be non-negative"));
    }

    if !is_allowed_license(&song.composition_license_spdx) {
        errors.push(format!(
            "{label}: composition_license_spdx '{}' is not in DP/CC0 allow-list",
            song.composition_license_spdx
        ));
    }

    if song.composition_source_name.trim().is_empty() {
        let msg = format!("{label}: composition_source_name must not be empty");
        errors.push(msg);
    }

    if song.assets.is_empty() {
        errors.push(format!("{label}: must declare at least one MIDI asset"));
        return;
    }

    let primary_count = song.assets.iter().filter(|asset| asset.is_primary).count();
    if primary_count != 1 {
        errors.push(format!(
            "{label}: must have exactly 1 primary MIDI asset (found {primary_count})"
        ));
    }

    for (asset_idx, asset) in song.assets.iter().enumerate() {
        validate_asset_entry(&label, asset_idx, asset, seen_hashes, errors);
    }
}

fn validate_asset_entry(
    song_label: &str,
    asset_idx: usize,
    asset: &ManifestMidiAssetEntry,
    seen_hashes: &mut HashSet<String>,
    errors: &mut Vec<String>,
) {
    let label = format!("{song_label}.assets[{asset_idx}]");

    if !is_valid_sha256_hex(&asset.file_sha256) {
        let msg = format!("{label}: file_sha256 must be 64 lowercase hex characters");
        errors.push(msg);
    } else if !seen_hashes.insert(asset.file_sha256.clone()) {
        errors.push(format!("{label}: duplicate file_sha256 across catalog"));
    }

    if !is_valid_sha256_hex(&asset.chart_fingerprint) {
        errors.push(format!(
            "{label}: chart_fingerprint must be 64 lowercase hex characters"
        ));
    }

    if asset.fingerprint_version <= 0 {
        errors.push(format!("{label}: fingerprint_version must be positive"));
    }

    if asset.file_size_bytes <= 0 || asset.file_size_bytes as usize > MAX_MIDI_BYTES {
        let msg = format!("{label}: file_size_bytes must be within 1..={MAX_MIDI_BYTES}");
        errors.push(msg);
    }

    if !matches!(asset.smf_format, 0 | 1) {
        errors.push(format!("{label}: smf_format must be 0 or 1"));
    }

    if asset.ticks_per_quarter <= 0 {
        errors.push(format!("{label}: ticks_per_quarter must be positive"));
    }

    if asset.track_count <= 0 {
        errors.push(format!("{label}: track_count must be positive"));
    }

    if asset.note_count < 0 {
        errors.push(format!("{label}: note_count must be non-negative"));
    }

    if !is_safe_storage_key(&asset.storage_key) {
        errors.push(format!(
            "{label}: storage_key '{}' must be a safe relative path",
            asset.storage_key
        ));
    }

    if !is_allowed_license(&asset.midi_license_spdx) {
        errors.push(format!(
            "{label}: midi_license_spdx '{}' is not in DP/CC0 allow-list (each MIDI file requires independent license proof)",
            asset.midi_license_spdx
        ));
    }

    if asset.midi_source_name.trim().is_empty() {
        errors.push(format!("{label}: midi_source_name must not be empty"));
    }
}
