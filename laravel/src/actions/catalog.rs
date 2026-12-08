use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use laravel::db;
use laravel::model::{create, update};
use laravel::storage::{self, NotFound};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::sync::Mutex;

use crate::models::{MidiAsset, Song};
use crate::support::catalog::{CATALOG_DISK, MAX_DIFFICULTY_TIER, MAX_MIDI_BYTES};
use crate::support::catalog::{MIN_DIFFICULTY_TIER, has_valid_smf_header, is_allowed_license};
use crate::support::catalog::{is_safe_storage_key, is_valid_sha256_hex};
use crate::support::sha256::sha256_hex;

static SYNC_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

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

#[derive(Debug, Clone, Copy, Default)]
pub struct CatalogSyncOptions {
    pub dry_run: bool,
    pub check_files: bool,
}

impl CatalogSyncOptions {
    pub const fn new(dry_run: bool, check_files: bool) -> Self {
        let mut opts = Self {
            dry_run: false,
            check_files: false,
        };
        opts.dry_run = dry_run;
        opts.check_files = check_files;
        opts
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CatalogSyncReport {
    pub dry_run: bool,
    pub songs_created: usize,
    pub songs_updated: usize,
    pub songs_unchanged: usize,
    pub songs_archived: usize,
    pub assets_created: usize,
    pub assets_updated: usize,
    pub assets_unchanged: usize,
    pub primaries_switched: usize,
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

#[derive(Debug, Error)]
pub enum CatalogSyncError {
    #[error("catalog manifest validation failed ({} error(s))", .0.len())]
    InvalidManifest(Vec<String>),
    #[error("refusing empty manifest sync: {published_songs} published song(s) exist")]
    EmptyManifestRefused { published_songs: usize },
    #[error("catalog MIDI file verification failed ({} error(s))", .0.len())]
    FileVerificationFailed(Vec<String>),
    #[error("file_sha256 '{file_sha256}' is already owned by another song")]
    AssetOwnershipConflict { file_sha256: String },
    #[error("{0}")]
    Framework(laravel::Error),
}

impl From<laravel::Error> for CatalogSyncError {
    fn from(err: laravel::Error) -> Self {
        Self::Framework(err)
    }
}

pub fn default_manifest_path() -> PathBuf {
    let relative = PathBuf::from("database/catalog/manifest.json");
    if relative.exists() {
        return relative;
    }

    Path::new(env!("CARGO_MANIFEST_DIR")).join("database/catalog/manifest.json")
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

pub type SyncResult = Result<CatalogSyncReport, CatalogSyncError>;
pub type VerifyFilesResult = Result<usize, Vec<String>>;

pub async fn verify_manifest_files(manifest: &CatalogManifest, disk: &str) -> VerifyFilesResult {
    validate_manifest(manifest)?;

    let disk = match storage::disk(disk) {
        Ok(disk) => disk,
        Err(err) => {
            let msg = format!("failed to open storage disk '{disk}': {err}");
            return Err(vec![msg]);
        }
    };

    let mut checked = 0usize;
    let mut errors = Vec::new();

    for song in &manifest.songs {
        for asset in &song.assets {
            checked += 1;
            let key = &asset.storage_key;
            match disk.get(key).await {
                Ok(bytes) => {
                    let actual_len = bytes.len() as i64;
                    if actual_len != asset.file_size_bytes {
                        let expected = asset.file_size_bytes;
                        errors.push(format!(
                            "{} ({key}): size mismatch (expected {expected}, got {actual_len})",
                            song.slug
                        ));
                        continue;
                    }

                    if let Err(err) = verify_midi_bytes(&bytes, &asset.file_sha256) {
                        errors.push(format!("{} ({key}): {err}", song.slug));
                    }
                }
                Err(err) if err.is::<NotFound>() => {
                    errors.push(format!("{} ({key}): file not found on disk", song.slug));
                }
                Err(err) => {
                    errors.push(format!("{} ({key}): storage error: {err}", song.slug));
                }
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(checked)
}

pub async fn sync_manifest(
    manifest: &CatalogManifest,
    options: CatalogSyncOptions,
) -> Result<CatalogSyncReport, CatalogSyncError> {
    validate_manifest(manifest).map_err(CatalogSyncError::InvalidManifest)?;

    if options.check_files {
        verify_manifest_files(manifest, CATALOG_DISK)
            .await
            .map_err(CatalogSyncError::FileVerificationFailed)?;
    }

    let mutex = SYNC_LOCK.get_or_init(|| Mutex::new(()));
    let _guard = mutex.lock().await;

    if options.dry_run {
        return plan_manifest_sync(manifest).await;
    }

    let domain_error = std::sync::Mutex::new(None::<CatalogSyncError>);
    let tx_result = db::transaction_with_attempts(3, async |_| {
        let outcome = apply_manifest_sync(manifest).await;
        match outcome {
            Ok(report) => Ok(report),
            Err(CatalogSyncError::Framework(err)) => Err(err),
            Err(err) => {
                let message = err.to_string();
                if let Ok(mut slot) = domain_error.lock() {
                    *slot = Some(err);
                }
                Err(laravel::Error::msg(message))
            }
        }
    })
    .await;

    match tx_result {
        Ok(report) => Ok(report),
        Err(err) => {
            if let Ok(mut slot) = domain_error.lock()
                && let Some(captured) = slot.take()
            {
                return Err(captured);
            }
            Err(CatalogSyncError::Framework(err))
        }
    }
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

async fn plan_manifest_sync(manifest: &CatalogManifest) -> SyncResult {
    let existing_songs = Song::query().with(Song::midi_assets).get().await?;
    let all_assets = MidiAsset::query().get().await?;
    let mut asset_owner_by_sha: HashMap<String, u64> = HashMap::new();
    for asset in all_assets {
        asset_owner_by_sha.insert(asset.file_sha256, asset.song_id);
    }

    if manifest.songs.is_empty() {
        let published = count_published(&existing_songs);
        if published > 0 {
            return Err(CatalogSyncError::EmptyManifestRefused {
                published_songs: published,
            });
        }
        return Ok(CatalogSyncReport {
            dry_run: true,
            ..Default::default()
        });
    }

    let mut report = CatalogSyncReport {
        dry_run: true,
        ..Default::default()
    };

    let mut by_slug: HashMap<&str, &Song> = HashMap::new();
    for song in &existing_songs {
        by_slug.insert(song.slug.as_str(), song);
    }
    let manifest_slugs: HashSet<&str> = manifest.songs.iter().map(|s| s.slug.as_str()).collect();

    for entry in &manifest.songs {
        if let Some(song) = by_slug.get(entry.slug.as_str()) {
            if song_needs_update(song, entry, &manifest.manifest_version) {
                report.songs_updated += 1;
            } else {
                report.songs_unchanged += 1;
            }

            let existing_assets = song.midi_assets.try_loaded().unwrap_or(&[]);
            let mut by_sha: HashMap<&str, &MidiAsset> = HashMap::new();
            for asset in existing_assets {
                by_sha.insert(asset.file_sha256.as_str(), asset);
            }
            let current_primary_sha = existing_assets
                .iter()
                .find(|a| a.is_primary)
                .map(|a| a.file_sha256.as_str());

            for asset_entry in &entry.assets {
                if let Some(&owner_id) = asset_owner_by_sha.get(&asset_entry.file_sha256)
                    && owner_id != song.id
                {
                    return Err(CatalogSyncError::AssetOwnershipConflict {
                        file_sha256: asset_entry.file_sha256.clone(),
                    });
                }

                if let Some(existing) = by_sha.get(asset_entry.file_sha256.as_str()) {
                    if asset_needs_update(existing, asset_entry) {
                        report.assets_updated += 1;
                    } else {
                        report.assets_unchanged += 1;
                    }
                    if !existing.is_primary && asset_entry.is_primary {
                        report.primaries_switched += 1;
                    }
                } else {
                    report.assets_created += 1;
                    if asset_entry.is_primary
                        && current_primary_sha.is_some()
                        && current_primary_sha != Some(asset_entry.file_sha256.as_str())
                    {
                        report.primaries_switched += 1;
                    }
                }
            }
        } else {
            report.songs_created += 1;
            for asset_entry in &entry.assets {
                if asset_owner_by_sha.contains_key(&asset_entry.file_sha256) {
                    return Err(CatalogSyncError::AssetOwnershipConflict {
                        file_sha256: asset_entry.file_sha256.clone(),
                    });
                }
                report.assets_created += 1;
            }
        }
    }

    for song in &existing_songs {
        if song.status == "published" && !manifest_slugs.contains(song.slug.as_str()) {
            report.songs_archived += 1;
        }
    }

    Ok(report)
}

async fn apply_manifest_sync(manifest: &CatalogManifest) -> SyncResult {
    let existing_songs = Song::query().with(Song::midi_assets).get().await?;

    if manifest.songs.is_empty() {
        let published = count_published(&existing_songs);
        if published > 0 {
            return Err(CatalogSyncError::EmptyManifestRefused {
                published_songs: published,
            });
        }
        return Ok(CatalogSyncReport::default());
    }

    let now: laravel::time::Timestamp = laravel::now().into();
    let mut report = CatalogSyncReport::default();
    let mut by_slug: HashMap<String, Song> = HashMap::new();
    for song in existing_songs {
        by_slug.insert(song.slug.clone(), song);
    }
    let manifest_slugs: HashSet<&str> = manifest.songs.iter().map(|s| s.slug.as_str()).collect();

    for entry in &manifest.songs {
        let song = if let Some(mut existing) = by_slug.remove(&entry.slug) {
            if song_needs_update(&existing, entry, &manifest.manifest_version) {
                let published_at = existing.published_at.or(Some(now));
                update!(existing {
                    title: entry.title.clone(),
                    composer: entry.composer.clone(),
                    arranger: entry.arranger.clone(),
                    catalog_ref: entry.catalog_ref.clone(),
                    difficulty_tier: entry.difficulty_tier,
                    default_bpm: entry.default_bpm,
                    time_signature: entry.time_signature.clone(),
                    key_signature: entry.key_signature.clone(),
                    duration_ms: entry.duration_ms,
                    has_left_hand: entry.has_left_hand,
                    has_right_hand: entry.has_right_hand,
                    status: "published",
                    composition_license_spdx: entry.composition_license_spdx.clone(),
                    composition_source_name: entry.composition_source_name.clone(),
                    composition_source_url: entry.composition_source_url.clone(),
                    composition_attribution: entry.composition_attribution.clone(),
                    manifest_version: manifest.manifest_version.clone(),
                    license_verified_at: Some(now),
                    published_at: published_at,
                })
                .await?;
                report.songs_updated += 1;
            } else {
                report.songs_unchanged += 1;
            }
            existing
        } else {
            let created = create!(Song {
                slug: entry.slug.clone(),
                title: entry.title.clone(),
                composer: entry.composer.clone(),
                arranger: entry.arranger.clone(),
                catalog_ref: entry.catalog_ref.clone(),
                difficulty_tier: entry.difficulty_tier,
                default_bpm: entry.default_bpm,
                time_signature: entry.time_signature.clone(),
                key_signature: entry.key_signature.clone(),
                duration_ms: entry.duration_ms,
                has_left_hand: entry.has_left_hand,
                has_right_hand: entry.has_right_hand,
                status: "published",
                composition_license_spdx: entry.composition_license_spdx.clone(),
                composition_source_name: entry.composition_source_name.clone(),
                composition_source_url: entry.composition_source_url.clone(),
                composition_attribution: entry.composition_attribution.clone(),
                manifest_version: manifest.manifest_version.clone(),
                license_verified_at: Some(now),
                published_at: Some(now),
            })
            .await?;
            report.songs_created += 1;
            created
        };

        sync_song_assets(song.id, &entry.assets, now, &mut report).await?;
    }

    for (_, mut orphan) in by_slug {
        if orphan.status == "published" && !manifest_slugs.contains(orphan.slug.as_str()) {
            update!(orphan { status: "archived" }).await?;
            report.songs_archived += 1;
        }
    }

    Ok(report)
}

async fn sync_song_assets(
    song_id: u64,
    entries: &[ManifestMidiAssetEntry],
    now: laravel::time::Timestamp,
    report: &mut CatalogSyncReport,
) -> Result<(), CatalogSyncError> {
    let query = MidiAsset::query().filter(MidiAsset::song_id.eq(song_id));
    let existing = query.get().await?;

    let primary_entry = entries.iter().find(|a| a.is_primary);
    let desired_primary_sha = primary_entry.map(|a| a.file_sha256.as_str());

    let mut by_sha: HashMap<String, MidiAsset> = HashMap::new();
    let mut demoted_previous_primary = false;

    for mut asset in existing {
        if asset.is_primary && desired_primary_sha != Some(asset.file_sha256.as_str()) {
            update!(asset { is_primary: false }).await?;
            demoted_previous_primary = true;
        }
        by_sha.insert(asset.file_sha256.clone(), asset);
    }

    for entry in entries {
        if let Some(mut asset) = by_sha.remove(&entry.file_sha256) {
            let was_primary = asset.is_primary;
            if asset_needs_update(&asset, entry) {
                update!(asset {
                    chart_fingerprint: entry.chart_fingerprint.clone(),
                    fingerprint_version: entry.fingerprint_version,
                    file_size_bytes: entry.file_size_bytes,
                    smf_format: entry.smf_format,
                    ticks_per_quarter: entry.ticks_per_quarter,
                    track_count: entry.track_count,
                    note_count: entry.note_count,
                    storage_disk: CATALOG_DISK,
                    storage_key: entry.storage_key.clone(),
                    is_primary: entry.is_primary,
                    midi_license_spdx: entry.midi_license_spdx.clone(),
                    midi_source_name: entry.midi_source_name.clone(),
                    midi_source_url: entry.midi_source_url.clone(),
                    midi_attribution: entry.midi_attribution.clone(),
                    midi_license_verified_at: Some(now),
                })
                .await?;
                report.assets_updated += 1;
                if !was_primary && entry.is_primary {
                    report.primaries_switched += 1;
                }
            } else {
                report.assets_unchanged += 1;
            }
        } else {
            let existing_global = MidiAsset::query()
                .filter(MidiAsset::file_sha256.eq(&entry.file_sha256))
                .first()
                .await?;
            if existing_global.is_some() {
                return Err(CatalogSyncError::AssetOwnershipConflict {
                    file_sha256: entry.file_sha256.clone(),
                });
            }

            create!(MidiAsset {
                song_id: song_id,
                file_sha256: entry.file_sha256.clone(),
                chart_fingerprint: entry.chart_fingerprint.clone(),
                fingerprint_version: entry.fingerprint_version,
                file_size_bytes: entry.file_size_bytes,
                smf_format: entry.smf_format,
                ticks_per_quarter: entry.ticks_per_quarter,
                track_count: entry.track_count,
                note_count: entry.note_count,
                storage_disk: CATALOG_DISK,
                storage_key: entry.storage_key.clone(),
                is_primary: entry.is_primary,
                midi_license_spdx: entry.midi_license_spdx.clone(),
                midi_source_name: entry.midi_source_name.clone(),
                midi_source_url: entry.midi_source_url.clone(),
                midi_attribution: entry.midi_attribution.clone(),
                midi_license_verified_at: Some(now),
            })
            .await?;
            report.assets_created += 1;
            if entry.is_primary && demoted_previous_primary {
                report.primaries_switched += 1;
            }
        }
    }

    Ok(())
}

fn count_published(songs: &[Song]) -> usize {
    songs.iter().filter(|s| s.status == "published").count()
}

fn song_needs_update(song: &Song, entry: &ManifestSongEntry, manifest_version: &str) -> bool {
    song.title != entry.title
        || song.composer != entry.composer
        || song.arranger != entry.arranger
        || song.catalog_ref != entry.catalog_ref
        || song.difficulty_tier != entry.difficulty_tier
        || song.default_bpm != entry.default_bpm
        || song.time_signature != entry.time_signature
        || song.key_signature != entry.key_signature
        || song.duration_ms != entry.duration_ms
        || song.has_left_hand != entry.has_left_hand
        || song.has_right_hand != entry.has_right_hand
        || song.status != "published"
        || song.composition_license_spdx != entry.composition_license_spdx
        || song.composition_source_name != entry.composition_source_name
        || song.composition_source_url != entry.composition_source_url
        || song.composition_attribution != entry.composition_attribution
        || song.manifest_version != manifest_version
}

fn asset_needs_update(asset: &MidiAsset, entry: &ManifestMidiAssetEntry) -> bool {
    asset.chart_fingerprint != entry.chart_fingerprint
        || asset.fingerprint_version != entry.fingerprint_version
        || asset.file_size_bytes != entry.file_size_bytes
        || asset.smf_format != entry.smf_format
        || asset.ticks_per_quarter != entry.ticks_per_quarter
        || asset.track_count != entry.track_count
        || asset.note_count != entry.note_count
        || asset.storage_disk != CATALOG_DISK
        || asset.storage_key != entry.storage_key
        || asset.is_primary != entry.is_primary
        || asset.midi_license_spdx != entry.midi_license_spdx
        || asset.midi_source_name != entry.midi_source_name
        || asset.midi_source_url != entry.midi_source_url
        || asset.midi_attribution != entry.midi_attribution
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
