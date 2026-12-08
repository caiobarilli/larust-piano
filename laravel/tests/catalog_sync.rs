use std::path::PathBuf;

use app::actions::catalog::{CatalogManifest, CatalogSyncError, CatalogSyncOptions};
use app::actions::catalog::{ManifestMidiAssetEntry, ManifestSongEntry, sync_manifest};
use app::models::{MidiAsset, Song};
use app::support::catalog::CATALOG_DISK;
use app::support::sha256::sha256_hex;
use laravel::storage;
use laravel::testing::prelude::*;

fn synthetic_smf(note: u8) -> Vec<u8> {
    #[rustfmt::skip]
    let bytes = vec![
        b'M', b'T', b'h', b'd', 0x00, 0x00, 0x00, 0x06, 0x00, 0x00, 0x00, 0x01, 0x01, 0xE0,
        b'M', b'T', b'r', b'k', 0x00, 0x00, 0x00, 0x0C, 0x00, 0x90, note, 0x40, 0x83, 0x60,
        0x80, note, 0x00, 0x00, 0xFF, 0x2F, 0x00,
    ];
    bytes
}

fn asset_entry(seed: &str, bytes: &[u8], key: &str, is_primary: bool) -> ManifestMidiAssetEntry {
    ManifestMidiAssetEntry {
        file_sha256: sha256_hex(bytes),
        chart_fingerprint: sha256_hex(format!("chart-{seed}").as_bytes()),
        fingerprint_version: 1,
        file_size_bytes: bytes.len() as i64,
        smf_format: 0,
        ticks_per_quarter: 480,
        track_count: 1,
        note_count: 1,
        storage_key: key.to_string(),
        is_primary,
        midi_license_spdx: "CC0-1.0".to_string(),
        midi_source_name: "Synthetic Test Transcription".to_string(),
        midi_source_url: None,
        midi_attribution: None,
    }
}

fn song_entry(slug: &str, title: &str, assets: Vec<ManifestMidiAssetEntry>) -> ManifestSongEntry {
    ManifestSongEntry {
        slug: slug.to_string(),
        title: title.to_string(),
        composer: "Public Domain Composer".to_string(),
        arranger: None,
        catalog_ref: None,
        difficulty_tier: 2,
        default_bpm: 120,
        time_signature: "4/4".to_string(),
        key_signature: Some("C Major".to_string()),
        duration_ms: 30_000,
        has_left_hand: true,
        has_right_hand: true,
        composition_license_spdx: "PDM-1.0".to_string(),
        composition_source_name: "Public Domain Archive".to_string(),
        composition_source_url: None,
        composition_attribution: None,
        assets,
    }
}

fn two_song_manifest() -> CatalogManifest {
    let bytes_a = synthetic_smf(0x3C);
    let bytes_b = synthetic_smf(0x40);
    CatalogManifest {
        schema_version: 1,
        manifest_version: "2026-12-08.1".to_string(),
        allowed_licenses: vec!["CC0-1.0".to_string(), "PDM-1.0".to_string()],
        songs: vec![
            song_entry(
                "prelude-a",
                "Prelude A",
                vec![asset_entry("a1", &bytes_a, "synthetic/a1.mid", true)],
            ),
            song_entry(
                "etude-b",
                "Etude B",
                vec![asset_entry("b1", &bytes_b, "synthetic/b1.mid", true)],
            ),
        ],
    }
}

#[laravel::test]
async fn sync_idempotency_primary_switch_and_archive(app: Application) -> laravel::Result<()> {
    let manifest_v1 = two_song_manifest();
    let opts = CatalogSyncOptions::default();

    let first = sync_manifest(&manifest_v1, opts)
        .await
        .expect("initial sync must succeed");
    assert_eq!(first.songs_created, 2);
    assert_eq!(first.assets_created, 2);
    assert_eq!(first.songs_archived, 0);

    let second = sync_manifest(&manifest_v1, opts)
        .await
        .expect("idempotent replay must succeed");
    assert_eq!(second.songs_created, 0);
    assert_eq!(second.songs_updated, 0);
    assert_eq!(second.songs_unchanged, 2);
    assert_eq!(second.assets_unchanged, 2);
    assert_eq!(second.songs_archived, 0);

    let bytes_a1 = synthetic_smf(0x3C);
    let bytes_a2 = synthetic_smf(0x43);
    let manifest_v2 = CatalogManifest {
        schema_version: 1,
        manifest_version: "2026-12-08.2".to_string(),
        allowed_licenses: vec!["CC0-1.0".to_string(), "PDM-1.0".to_string()],
        songs: vec![song_entry(
            "prelude-a",
            "Prelude A (Revised)",
            vec![
                asset_entry("a1", &bytes_a1, "synthetic/a1.mid", false),
                asset_entry("a2", &bytes_a2, "synthetic/a2.mid", true),
            ],
        )],
    };

    let third = sync_manifest(&manifest_v2, opts).await;
    let third = third.expect("v2 sync must succeed");
    assert_eq!(third.songs_updated, 1);
    assert_eq!(third.songs_archived, 1);
    assert_eq!(third.assets_created, 1);
    assert_eq!(third.primaries_switched, 1);

    app.assert_database_has("songs", json!({ "slug": "etude-b", "status": "archived" }))
        .await;

    let archived = Song::query()
        .with(Song::midi_assets)
        .filter(Song::slug.eq("etude-b"))
        .first()
        .await?
        .expect("archived song must remain in DB");
    assert!(archived.published_at.is_some());
    assert_eq!(archived.midi_assets.try_loaded().unwrap().len(), 1);

    let revised = Song::query()
        .with(Song::midi_assets)
        .filter(Song::slug.eq("prelude-a"))
        .first()
        .await?
        .expect("revised song must exist");
    let assets = revised.midi_assets.try_loaded().unwrap();
    assert_eq!(assets.len(), 2);
    let primaries: Vec<&MidiAsset> = assets.iter().filter(|a| a.is_primary).collect();
    assert_eq!(primaries.len(), 1);
    assert_eq!(primaries[0].file_sha256, sha256_hex(&bytes_a2));

    Ok(())
}

#[laravel::test]
async fn dry_run_previews_plan_without_persisting(app: Application) -> laravel::Result<()> {
    let manifest = two_song_manifest();
    let opts = CatalogSyncOptions {
        dry_run: true,
        check_files: false,
    };

    let report = sync_manifest(&manifest, opts).await;
    let report = report.expect("dry-run must succeed");
    assert!(report.dry_run);
    assert_eq!(report.songs_created, 2);
    assert_eq!(report.assets_created, 2);

    app.assert_database_empty("songs").await;
    app.assert_database_empty("midi_assets").await;

    Ok(())
}

#[laravel::test]
async fn empty_manifest_never_archives_live_catalog(app: Application) -> laravel::Result<()> {
    let empty = CatalogManifest {
        schema_version: 1,
        manifest_version: "2026-12-08.1".to_string(),
        allowed_licenses: vec!["CC0-1.0".to_string(), "PDM-1.0".to_string()],
        songs: vec![],
    };

    let empty_on_empty = sync_manifest(&empty, CatalogSyncOptions::default())
        .await
        .expect("empty manifest on empty DB must be a safe no-op");
    assert_eq!(empty_on_empty.songs_archived, 0);

    let live = two_song_manifest();
    sync_manifest(&live, CatalogSyncOptions::default())
        .await
        .expect("seed sync must succeed");

    let err = sync_manifest(&empty, CatalogSyncOptions::default())
        .await
        .expect_err("empty manifest must be refused when published songs exist");
    assert!(matches!(
        err,
        CatalogSyncError::EmptyManifestRefused { published_songs: 2 }
    ));

    let p_a = json!({ "slug": "prelude-a", "status": "published" });
    app.assert_database_has("songs", p_a).await;
    let p_b = json!({ "slug": "etude-b", "status": "published" });
    app.assert_database_has("songs", p_b).await;

    Ok(())
}

#[laravel::test]
async fn invalid_manifest_and_failure_roll_back(app: Application) -> laravel::Result<()> {
    let mut invalid = two_song_manifest();
    invalid.songs[0].assets[0].midi_license_spdx = "MIT".to_string();

    let err = sync_manifest(&invalid, CatalogSyncOptions::default())
        .await
        .expect_err("invalid license must fail before DB writes");
    assert!(matches!(err, CatalogSyncError::InvalidManifest(_)));
    app.assert_database_empty("songs").await;

    let shared_bytes = synthetic_smf(0x45);
    let shared_len = shared_bytes.len() as i64;
    let shared_sha = sha256_hex(&shared_bytes);
    let owner_factory = Song::factory().state(|s, _| s.slug("existing-owner"));
    let owner = owner_factory.create().await?;
    MidiAsset::factory()
        .for_(MidiAsset::song, &owner)
        .primary()
        .state(move |a, _| {
            let a = a.file_sha256(shared_sha.clone());
            a.file_size_bytes(shared_len)
        })
        .create()
        .await?;

    let first_bytes = synthetic_smf(0x3E);
    let conflict_manifest = CatalogManifest {
        schema_version: 1,
        manifest_version: "2026-12-08.3".to_string(),
        allowed_licenses: vec!["CC0-1.0".to_string(), "PDM-1.0".to_string()],
        songs: vec![
            song_entry(
                "should-rollback",
                "Should Rollback",
                vec![asset_entry("rb", &first_bytes, "synthetic/rb.mid", true)],
            ),
            song_entry(
                "conflict-song",
                "Conflict Song",
                vec![asset_entry("dup", &shared_bytes, "synthetic/dup.mid", true)],
            ),
        ],
    };

    let conflict_err = sync_manifest(&conflict_manifest, CatalogSyncOptions::default())
        .await
        .expect_err("asset ownership conflict must abort and roll back");
    match conflict_err {
        CatalogSyncError::AssetOwnershipConflict { .. } => {}
        other => panic!("expected AssetOwnershipConflict, got: {other}"),
    }

    app.assert_database_missing("songs", json!({ "slug": "should-rollback" }))
        .await;
    app.assert_database_missing("songs", json!({ "slug": "conflict-song" }))
        .await;
    let owner_row = json!({ "slug": "existing-owner", "status": "published" });
    app.assert_database_has("songs", owner_row).await;

    Ok(())
}

#[laravel::test]
async fn concurrent_syncs_preserve_consistency(app: Application) -> laravel::Result<()> {
    let manifest = two_song_manifest();
    let opts = CatalogSyncOptions::default();

    let fut_a = sync_manifest(&manifest, opts);
    let fut_b = sync_manifest(&manifest, opts);
    let (res_a, res_b) = tokio::join!(fut_a, fut_b);

    let report_a = res_a.expect("first concurrent sync must succeed");
    let report_b = res_b.expect("second concurrent sync must succeed");
    assert_eq!(report_a.songs_created + report_b.songs_created, 2);
    assert_eq!(report_a.songs_unchanged + report_b.songs_unchanged, 2);

    app.assert_database_count("songs", 2).await;
    app.assert_database_count("midi_assets", 2).await;

    Ok(())
}

#[laravel::test]
async fn console_verify_and_sync_commands(app: Application) -> laravel::Result<()> {
    let disk = storage::fake(CATALOG_DISK)?;
    let bytes = synthetic_smf(0x3C);
    let key = "synthetic/console-a1.mid";
    disk.put(key, bytes.as_slice()).await?;

    let manifest = CatalogManifest {
        schema_version: 1,
        manifest_version: "2026-12-08.1".to_string(),
        allowed_licenses: vec!["CC0-1.0".to_string(), "PDM-1.0".to_string()],
        songs: vec![song_entry(
            "console-prelude",
            "Console Prelude",
            vec![asset_entry("c1", &bytes, key, true)],
        )],
    };

    let tmp_path = temp_manifest_path("valid");
    let json_text = serde_json::to_string_pretty(&manifest).expect("serialize manifest");
    std::fs::write(&tmp_path, json_text).expect("write temp manifest");
    let path_str = tmp_path.to_string_lossy().into_owned();

    app.command("catalog:verify")
        .await
        .assert_successful()
        .assert_error_output_contains("Catalog manifest valid");

    app.command_args(["catalog:verify", "--manifest", &path_str, "--check-files"])
        .await
        .assert_successful()
        .assert_error_output_contains("1 MIDI file(s) verified");

    app.command_args(["catalog:sync", "--manifest", &path_str, "--dry-run"])
        .await
        .assert_successful()
        .assert_error_output_contains("dry-run");
    app.assert_database_empty("songs").await;

    app.command_args(["catalog:sync", "--manifest", &path_str, "--check-files"])
        .await
        .assert_successful()
        .assert_error_output_contains("applied");
    let synced_row = json!({ "slug": "console-prelude", "status": "published" });
    app.assert_database_has("songs", synced_row).await;

    app.command("catalog:sync")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("refused");

    let _ = std::fs::remove_file(&tmp_path);

    Ok(())
}

fn temp_manifest_path(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let pid = std::process::id();
    std::env::temp_dir().join(format!("larust-piano-manifest-{tag}-{pid}-{nanos}.json"))
}
