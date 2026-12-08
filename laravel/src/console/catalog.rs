use std::path::PathBuf;

use laravel::console::{Console, command};

use crate::actions::catalog::{CatalogSyncError, CatalogSyncOptions};
use crate::actions::catalog::{default_manifest_path, load_manifest_file};
use crate::actions::catalog::{sync_manifest, validate_manifest, verify_manifest_files};
use crate::support::catalog::CATALOG_DISK;

/// Verify the DP/CC0 catalog manifest and optionally check MIDI files on disk.
#[command("catalog:verify")]
pub async fn verify_catalog(
    /// Path to the catalog manifest JSON file.
    #[arg(long)]
    manifest: Option<PathBuf>,
    /// Also verify MIDI files on the catalog storage disk (SMF header, size, SHA-256).
    #[arg(long)]
    check_files: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let path = manifest.unwrap_or_else(default_manifest_path);
    let parsed = match load_manifest_file(&path) {
        Ok(parsed) => parsed,
        Err(err) => {
            console.error(err);
            return Ok(1);
        }
    };

    if let Err(errors) = validate_manifest(&parsed) {
        let count = errors.len();
        console.error(format!("Manifest validation failed ({count} error(s)):"));
        for err in errors {
            console.error(format!("  - {err}"));
        }
        return Ok(1);
    }

    if check_files {
        match verify_manifest_files(&parsed, CATALOG_DISK).await {
            Ok(checked) => {
                console.success(format!(
                    "Catalog manifest valid ({} song(s), {checked} MIDI file(s) verified).",
                    parsed.songs.len()
                ));
            }
            Err(errors) => {
                let count = errors.len();
                console.error(format!("MIDI verification failed ({count} error(s)):"));
                for err in errors {
                    console.error(format!("  - {err}"));
                }
                return Ok(1);
            }
        }
    } else {
        console.success(format!(
            "Catalog manifest valid ({} song(s), schema v{}, version {}).",
            parsed.songs.len(),
            parsed.schema_version,
            parsed.manifest_version
        ));
    }

    Ok(0)
}

/// Synchronize the catalog manifest into the database transactionally and idempotently.
#[command("catalog:sync")]
pub async fn sync_catalog(
    /// Path to the catalog manifest JSON file.
    #[arg(long)]
    manifest: Option<PathBuf>,
    /// Preview planned changes without persisting anything to the database.
    #[arg(long)]
    dry_run: bool,
    /// Verify MIDI files on disk before synchronizing.
    #[arg(long)]
    check_files: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let path = manifest.unwrap_or_else(default_manifest_path);
    let parsed = match load_manifest_file(&path) {
        Ok(parsed) => parsed,
        Err(err) => {
            console.error(err);
            return Ok(1);
        }
    };

    let options = CatalogSyncOptions::new(dry_run, check_files);

    match sync_manifest(&parsed, options).await {
        Ok(report) => {
            let mode = if report.dry_run { "dry-run" } else { "applied" };
            let summary = format!(
                "Catalog sync ({mode}): songs +{} ~{} ={} archived:{}; assets +{} ~{} ={} primaries_switched:{}.",
                report.songs_created,
                report.songs_updated,
                report.songs_unchanged,
                report.songs_archived,
                report.assets_created,
                report.assets_updated,
                report.assets_unchanged,
                report.primaries_switched,
            );
            console.success(summary);
            Ok(0)
        }
        Err(CatalogSyncError::InvalidManifest(errors)) => {
            console.error(format!(
                "Catalog sync aborted: invalid manifest ({} error(s)).",
                errors.len()
            ));
            for err in errors {
                console.error(format!("  - {err}"));
            }
            Ok(1)
        }
        Err(CatalogSyncError::FileVerificationFailed(errors)) => {
            console.error(format!(
                "Catalog sync aborted: MIDI file verification failed ({} error(s)).",
                errors.len()
            ));
            for err in errors {
                console.error(format!("  - {err}"));
            }
            Ok(1)
        }
        Err(CatalogSyncError::EmptyManifestRefused { published_songs }) => {
            console.error(format!(
                "Catalog sync refused: empty manifest would archive {published_songs} published song(s)."
            ));
            Ok(1)
        }
        Err(CatalogSyncError::AssetOwnershipConflict { file_sha256 }) => {
            console.error(format!(
                "Catalog sync aborted: file_sha256 '{file_sha256}' belongs to another song."
            ));
            Ok(1)
        }
        Err(CatalogSyncError::Framework(err)) => Err(err),
    }
}
