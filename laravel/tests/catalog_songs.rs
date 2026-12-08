use app::actions::catalog::promote_primary_asset;
use app::models::{MidiAsset, Song};
use app::support::catalog::CATALOG_DISK;
use app::support::sha256::sha256_hex;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

fn synthetic_smf_bytes() -> Vec<u8> {
    // Minimal valid Standard MIDI File (format 0, 1 track, 480 ppq, single C4 note)
    #[rustfmt::skip]
    let bytes = vec![
        b'M', b'T', b'h', b'd', 0x00, 0x00, 0x00, 0x06, 0x00, 0x00, 0x00, 0x01, 0x01, 0xE0,
        b'M', b'T', b'r', b'k', 0x00, 0x00, 0x00, 0x0C, 0x00, 0x90, 0x3C, 0x40, 0x83, 0x60,
        0x80, 0x3C, 0x00, 0x00, 0xFF, 0x2F, 0x00,
    ];
    bytes
}

#[laravel::test]
async fn lists_published_songs_with_filters(app: Application) -> laravel::Result<()> {
    let bach = Song::factory()
        .with_difficulty(4)
        .state(|s, _| {
            s.slug("prelude-c-major")
                .title("Prelude in C Major")
                .composer("Johann Sebastian Bach")
                .composition_license_spdx("PDM-1.0")
        })
        .create()
        .await?;
    MidiAsset::factory()
        .for_(MidiAsset::song, &bach)
        .primary()
        .create()
        .await?;

    let satie = Song::factory()
        .with_difficulty(2)
        .state(|s, _| {
            s.slug("gymnopedie-1")
                .title("Gymnopedie No. 1")
                .composer("Erik Satie")
                .composition_license_spdx("CC0-1.0")
        })
        .create()
        .await?;
    MidiAsset::factory()
        .for_(MidiAsset::song, &satie)
        .primary()
        .create()
        .await?;

    Song::factory()
        .draft()
        .state(|s, _| s.slug("hidden-draft").title("Hidden Draft"))
        .create()
        .await?;

    Song::factory()
        .archived()
        .state(|s, _| s.slug("hidden-archived").title("Hidden Archived"))
        .create()
        .await?;

    app.get("/api/v1/catalog/songs")
        .await
        .assert_ok()
        .assert_json_path("total", 2);

    app.get("/api/v1/catalog/songs?difficulty=4")
        .await
        .assert_ok()
        .assert_json_path("total", 1)
        .assert_json_path("data.0.slug", "prelude-c-major")
        .assert_json_path("data.0.difficulty_tier", 4);

    app.get("/api/v1/catalog/songs?license=CC0-1.0&composer=Satie")
        .await
        .assert_ok()
        .assert_json_path("total", 1)
        .assert_json_path("data.0.slug", "gymnopedie-1");

    app.get("/api/v1/catalog/songs?per_page=1&page=1")
        .await
        .assert_ok()
        .assert_json_path("per_page", 1)
        .assert_json_path("total", 2);

    Ok(())
}

#[laravel::test]
async fn shows_song_detail_and_hides_non_published(app: Application) -> laravel::Result<()> {
    let song = Song::factory()
        .with_difficulty(3)
        .state(|s, _| {
            s.slug("minuet-g-major")
                .title("Minuet in G Major")
                .composer("Christian Petzold")
                .composition_license_spdx("PDM-1.0")
                .composition_source_name("IMSLP Public Domain")
        })
        .create()
        .await?;

    let asset = MidiAsset::factory()
        .for_(MidiAsset::song, &song)
        .primary()
        .state(|a, _| {
            a.midi_license_spdx("CC0-1.0")
                .midi_source_name("La Rust Piano Synthetic Transcription")
        })
        .create()
        .await?;

    let fp = asset.chart_fingerprint.as_str();
    let response = app.get("/api/v1/catalog/songs/minuet-g-major").await;
    response
        .assert_ok()
        .assert_json_path("slug", "minuet-g-major")
        .assert_json_path("composition_license_spdx", "PDM-1.0")
        .assert_json_path("primary_asset.file_sha256", asset.file_sha256.as_str())
        .assert_json_path("primary_asset.chart_fingerprint", fp)
        .assert_json_path("primary_asset.midi_license_spdx", "CC0-1.0");

    assert!(
        !response.text().contains("storage_key"),
        "API detail response must never expose internal storage_key"
    );

    let draft = Song::factory()
        .draft()
        .state(|s, _| s.slug("unpublished-study"))
        .create()
        .await?;
    MidiAsset::factory()
        .for_(MidiAsset::song, &draft)
        .primary()
        .create()
        .await?;

    app.get("/api/v1/catalog/songs/unpublished-study")
        .await
        .assert_not_found();

    let song_without_asset = Song::factory()
        .state(|s, _| s.slug("published-without-midi"))
        .create()
        .await?;
    let _ = song_without_asset;

    app.get("/api/v1/catalog/songs/published-without-midi")
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn downloads_midi_with_headers_and_etag_304(app: Application) -> laravel::Result<()> {
    let disk = storage::fake(CATALOG_DISK)?;
    let bytes = synthetic_smf_bytes();
    let file_sha256 = sha256_hex(&bytes);
    let chart_fingerprint = sha256_hex(b"placeholder-chart-fingerprint-v1");
    let storage_key = format!("synthetic/{file_sha256}.mid");

    disk.put(&storage_key, bytes.as_slice()).await?;

    let song_factory = Song::factory().state(|s, _| s.slug("synthetic-etude"));
    let song = song_factory.create().await?;

    create!(MidiAsset {
        song_id: song.id,
        file_sha256: file_sha256.clone(),
        chart_fingerprint: chart_fingerprint.clone(),
        fingerprint_version: 1_i16,
        file_size_bytes: bytes.len() as i64,
        smf_format: 0_i16,
        ticks_per_quarter: 480_i32,
        track_count: 1_i16,
        note_count: 1_i32,
        storage_disk: CATALOG_DISK,
        storage_key,
        is_primary: true,
        midi_license_spdx: "CC0-1.0",
        midi_source_name: "Synthetic Unit Fixture",
        midi_source_url: None::<String>,
        midi_attribution: None::<String>,
        midi_license_verified_at: Some(laravel::now()),
    })
    .await?;

    let expected_etag = format!("\"{file_sha256}\"");

    let response = app.get("/api/v1/catalog/songs/synthetic-etude/midi").await;
    response
        .assert_ok()
        .assert_download("synthetic-etude.mid")
        .assert_header("content-type", "audio/midi")
        .assert_header("etag", &expected_etag)
        .assert_header("x-content-sha256", &file_sha256)
        .assert_header("x-chart-fingerprint", &chart_fingerprint)
        .assert_header("x-fingerprint-version", "1");

    assert!(response.text().starts_with("MThd"));

    app.get("/api/v1/catalog/songs/synthetic-etude/midi")
        .header("if-none-match", &expected_etag)
        .await
        .assert_status(304)
        .assert_header("etag", &expected_etag);

    Ok(())
}

#[laravel::test]
async fn fails_closed_when_stored_midi_is_corrupted(app: Application) -> laravel::Result<()> {
    let disk = storage::fake(CATALOG_DISK)?;
    let valid_bytes = synthetic_smf_bytes();
    let expected_sha256 = sha256_hex(&valid_bytes);
    let storage_key = format!("synthetic/{expected_sha256}.mid");

    let mut tampered = valid_bytes.clone();
    let last_idx = tampered.len() - 1;
    tampered[last_idx] ^= 0xFF;
    disk.put(&storage_key, tampered.as_slice()).await?;

    let song_factory = Song::factory().state(|s, _| s.slug("corrupted-etude"));
    let song = song_factory.create().await?;

    MidiAsset::factory()
        .for_(MidiAsset::song, &song)
        .primary()
        .state(move |a, _| {
            a.file_sha256(expected_sha256.clone())
                .file_size_bytes(valid_bytes.len() as i64)
                .storage_key(storage_key.clone())
        })
        .create()
        .await?;

    app.get("/api/v1/catalog/songs/corrupted-etude/midi")
        .await
        .assert_status(500);

    Ok(())
}

#[laravel::test]
async fn enforces_single_primary_asset_per_song(_app: Application) -> laravel::Result<()> {
    let song = Song::factory().create().await?;

    let first_primary = MidiAsset::factory()
        .for_(MidiAsset::song, &song)
        .primary()
        .create()
        .await?;

    let duplicate_primary = MidiAsset::factory()
        .for_(MidiAsset::song, &song)
        .primary()
        .create()
        .await;
    assert!(
        duplicate_primary.is_err(),
        "database partial unique index must reject a second primary asset for the same song"
    );

    let secondary = MidiAsset::factory()
        .for_(MidiAsset::song, &song)
        .secondary()
        .create()
        .await?;

    let promoted = promote_primary_asset(song.id, secondary.id).await?;
    assert!(promoted.is_primary);

    let reloaded_first = MidiAsset::find_or_fail(first_primary.id).await?;
    assert!(!reloaded_first.is_primary);

    Ok(())
}
