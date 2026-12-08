use std::path::Path;

use app::actions::catalog::{CatalogIntegrityError, CatalogManifest};
use app::actions::catalog::{ManifestMidiAssetEntry, ManifestSongEntry};
use app::actions::catalog::{load_manifest_file, validate_manifest, verify_midi_bytes};
use app::models::{MidiAsset, Song};
use app::routes::api::CATALOG_MIDI_RATE_LIMIT_PER_MIN;
use app::support::sha256::sha256_hex;
use laravel::rate_limit::TooManyAttempts;
use laravel::testing::prelude::*;

fn valid_synthetic_manifest() -> CatalogManifest {
    CatalogManifest {
        schema_version: 1,
        manifest_version: "2026-12-08.1".to_string(),
        allowed_licenses: vec!["CC0-1.0".to_string(), "PDM-1.0".to_string()],
        songs: vec![ManifestSongEntry {
            slug: "synthetic-prelude".to_string(),
            title: "Synthetic Prelude".to_string(),
            composer: "Public Domain Composer".to_string(),
            arranger: None,
            catalog_ref: Some("SYN-001".to_string()),
            difficulty_tier: 2,
            default_bpm: 120,
            time_signature: "4/4".to_string(),
            key_signature: Some("C Major".to_string()),
            duration_ms: 45_000,
            has_left_hand: true,
            has_right_hand: true,
            composition_license_spdx: "PDM-1.0".to_string(),
            composition_source_name: "Public Domain".to_string(),
            composition_source_url: None,
            composition_attribution: None,
            assets: vec![ManifestMidiAssetEntry {
                file_sha256: sha256_hex(b"synthetic-midi-bytes"),
                chart_fingerprint: sha256_hex(b"synthetic-chart-bytes"),
                fingerprint_version: 1,
                file_size_bytes: 34,
                smf_format: 0,
                ticks_per_quarter: 480,
                track_count: 1,
                note_count: 1,
                storage_key: "synthetic/prelude.mid".to_string(),
                is_primary: true,
                midi_license_spdx: "CC0-1.0".to_string(),
                midi_source_name: "Synthetic Transcription".to_string(),
                midi_source_url: None,
                midi_attribution: None,
            }],
        }],
    }
}

#[laravel::test]
async fn manifest_lists_published_songs_deterministically(app: Application) -> laravel::Result<()> {
    let song_b = Song::factory()
        .state(|s, _| s.slug("b-piece").composition_license_spdx("PDM-1.0"))
        .create()
        .await?;
    MidiAsset::factory()
        .for_(MidiAsset::song, &song_b)
        .primary()
        .state(|a, _| a.midi_license_spdx("CC0-1.0"))
        .create()
        .await?;

    let song_a = Song::factory()
        .state(|s, _| s.slug("a-piece").composition_license_spdx("CC0-1.0"))
        .create()
        .await?;
    MidiAsset::factory()
        .for_(MidiAsset::song, &song_a)
        .primary()
        .state(|a, _| a.midi_license_spdx("PDM-1.0"))
        .create()
        .await?;

    let draft_factory = Song::factory().draft().state(|s, _| s.slug("c-draft"));
    let draft = draft_factory.create().await?;
    MidiAsset::factory()
        .for_(MidiAsset::song, &draft)
        .primary()
        .create()
        .await?;

    app.get("/api/v1/catalog/manifest")
        .await
        .assert_ok()
        .assert_json_path("schema_version", 1)
        .assert_json_path("count", 2)
        .assert_json_path("songs.0.slug", "a-piece")
        .assert_json_path("songs.0.composition_license_spdx", "CC0-1.0")
        .assert_json_path("songs.0.midi_license_spdx", "PDM-1.0")
        .assert_json_path("songs.1.slug", "b-piece")
        .assert_json_path("songs.1.composition_license_spdx", "PDM-1.0")
        .assert_json_path("songs.1.midi_license_spdx", "CC0-1.0");

    Ok(())
}

#[laravel::test]
fn committed_catalog_manifest_file_is_valid() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest_path = root.join("database/catalog/manifest.json");
    let manifest = load_manifest_file(&manifest_path).expect("manifest.json must parse");
    assert_eq!(validate_manifest(&manifest), Ok(()));
}

#[laravel::test]
fn rejects_unlicensed_midi_file_even_when_composition_is_public_domain() {
    let mut manifest = valid_synthetic_manifest();
    manifest.songs[0].composition_license_spdx = "PDM-1.0".to_string();
    manifest.songs[0].assets[0].midi_license_spdx = "All-Rights-Reserved".to_string();

    let errors = validate_manifest(&manifest).expect_err("must reject non-DP/CC0 MIDI file");
    assert!(
        errors.iter().any(|e| e.contains("midi_license_spdx")),
        "expected midi_license_spdx error, got: {errors:?}"
    );
}

#[laravel::test]
fn rejects_manifest_contract_violations() {
    let mut manifest = valid_synthetic_manifest();
    manifest.songs[0].difficulty_tier = 6;
    manifest.songs[0].assets[0].storage_key = "../outside.mid".to_string();
    let mut second_primary = manifest.songs[0].assets[0].clone();
    second_primary.file_sha256 = "not-a-hex-hash".to_string();
    manifest.songs[0].assets.push(second_primary);

    let errors = validate_manifest(&manifest).expect_err("must reject invalid manifest");
    assert!(errors.iter().any(|e| e.contains("difficulty_tier")));
    assert!(errors.iter().any(|e| e.contains("exactly 1 primary")));
    assert!(errors.iter().any(|e| e.contains("storage_key")));
    assert!(errors.iter().any(|e| e.contains("file_sha256")));
}

#[laravel::test]
fn verifies_synthetic_midi_bytes_integrity() {
    #[rustfmt::skip]
    let valid_smf: Vec<u8> = vec![
        b'M', b'T', b'h', b'd', 0x00, 0x00, 0x00, 0x06, 0x00, 0x00, 0x00, 0x01, 0x01, 0xE0,
        b'M', b'T', b'r', b'k', 0x00, 0x00, 0x00, 0x04, 0x00, 0xFF, 0x2F, 0x00,
    ];
    let hash = sha256_hex(&valid_smf);

    assert_eq!(verify_midi_bytes(&valid_smf, &hash), Ok(()));
    let empty_err = verify_midi_bytes(&[], &hash);
    assert_eq!(empty_err, Err(CatalogIntegrityError::EmptyFile));
    assert_eq!(
        verify_midi_bytes(b"NOT_A_MIDI_FILE_HEADER", &hash),
        Err(CatalogIntegrityError::InvalidSmfHeader)
    );
    assert!(matches!(
        verify_midi_bytes(&valid_smf, &"0".repeat(64)),
        Err(CatalogIntegrityError::Sha256Mismatch { .. })
    ));
}

#[laravel::test]
async fn manifest_supports_etag_and_if_none_match_304(app: Application) -> laravel::Result<()> {
    let f1 = Song::factory().state(|s, _| s.slug("etag-piece"));
    let song = f1.create().await?;
    MidiAsset::factory()
        .for_(MidiAsset::song, &song)
        .primary()
        .create()
        .await?;

    let first = app.get("/api/v1/catalog/manifest").await;
    first
        .assert_ok()
        .assert_header_present("etag")
        .assert_header_present("x-content-sha256")
        .assert_header_present("x-ratelimit-limit");

    let etag = first.header("etag").expect("etag header").to_string();

    app.get("/api/v1/catalog/manifest")
        .header("if-none-match", &etag)
        .await
        .assert_status(304)
        .assert_header("etag", &etag);

    let f2 = Song::factory().state(|s, _| s.slug("etag-piece-2"));
    let second_song = f2.create().await?;
    MidiAsset::factory()
        .for_(MidiAsset::song, &second_song)
        .primary()
        .create()
        .await?;

    let req = app.get("/api/v1/catalog/manifest");
    let refreshed = req.header("if-none-match", &etag).await;
    refreshed.assert_ok().assert_json_path("count", 2);
    assert_ne!(refreshed.header("etag"), Some(etag.as_str()));

    Ok(())
}

#[laravel::test]
async fn catalog_midi_route_enforces_native_rate_limiting(app: Application) -> laravel::Result<()> {
    for _ in 0..CATALOG_MIDI_RATE_LIMIT_PER_MIN {
        app.get("/api/v1/catalog/songs/missing-piece/midi")
            .await
            .assert_not_found();
    }

    app.get("/api/v1/catalog/songs/missing-piece/midi")
        .await
        .assert_status(429)
        .assert_header("x-ratelimit-remaining", "0")
        .assert_error::<TooManyAttempts>();

    app.travel(2.minutes());

    app.get("/api/v1/catalog/songs/missing-piece/midi")
        .await
        .assert_not_found();

    Ok(())
}
