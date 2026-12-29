use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{MidiAsset, Song};

#[laravel::query]
#[derive(Serialize)]
pub struct SongFilters {
    #[validate(max_length(120))]
    pub q: Option<String>,
    #[validate(max_length(120))]
    pub composer: Option<String>,
    #[validate(min_value(1), max_value(5))]
    pub difficulty: Option<i16>,
    #[validate(one_of(["CC0-1.0", "PDM-1.0"]))]
    pub license: Option<String>,
    #[default = 20]
    #[validate(min_value(1), max_value(100))]
    pub per_page: u64,
}

#[derive(Debug, Serialize)]
pub struct MidiAssetSummary {
    pub file_sha256: String,
    pub chart_fingerprint: String,
    pub fingerprint_version: i16,
    pub file_size_bytes: i64,
    pub smf_format: i16,
    pub ticks_per_quarter: i32,
    pub track_count: i16,
    pub note_count: i32,
    pub is_primary: bool,
    pub midi_license_spdx: String,
    pub midi_source_name: String,
    pub midi_source_url: Option<String>,
    pub midi_attribution: Option<String>,
}

impl From<&MidiAsset> for MidiAssetSummary {
    fn from(asset: &MidiAsset) -> Self {
        Self {
            file_sha256: asset.file_sha256.clone(),
            chart_fingerprint: asset.chart_fingerprint.clone(),
            fingerprint_version: asset.fingerprint_version,
            file_size_bytes: asset.file_size_bytes,
            smf_format: asset.smf_format,
            ticks_per_quarter: asset.ticks_per_quarter,
            track_count: asset.track_count,
            note_count: asset.note_count,
            is_primary: asset.is_primary,
            midi_license_spdx: asset.midi_license_spdx.clone(),
            midi_source_name: asset.midi_source_name.clone(),
            midi_source_url: asset.midi_source_url.clone(),
            midi_attribution: asset.midi_attribution.clone(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CatalogSongSummary {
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
    pub manifest_version: String,
    pub published_at: Option<Timestamp>,
    pub primary_asset: Option<MidiAssetSummary>,
}

#[derive(Debug, Serialize)]
pub struct CatalogSongDetail {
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
    pub manifest_version: String,
    pub published_at: Option<Timestamp>,
    pub primary_asset: MidiAssetSummary,
    pub assets: Vec<MidiAssetSummary>,
}

pub type SongListResponse = Json<Paginator<CatalogSongSummary>>;

pub async fn index(Query(filters): Query<SongFilters>) -> laravel::Result<SongListResponse> {
    let per_page = filters.per_page.clamp(1, 100);
    let q_filter = filters
        .q
        .as_ref()
        .map(|term| Song::title.contains(term) | Song::composer.contains(term));
    let composer_filter = filters
        .composer
        .as_ref()
        .map(|composer| Song::composer.contains(composer));
    let diff = filters.difficulty;
    let difficulty_filter = diff.map(|tier| Song::difficulty_tier.eq(tier));
    let license_filter = filters
        .license
        .as_ref()
        .map(|spdx| Song::composition_license_spdx.eq(spdx));

    let songs = Song::query()
        .with(Song::midi_assets)
        .filter(Song::status.eq("published") & Song::published_at.is_not_null())
        .filter(q_filter)
        .filter(composer_filter)
        .filter(difficulty_filter)
        .filter(license_filter)
        .order_by(Song::published_at.desc())
        .order_by(Song::id.desc())
        .paginate(per_page)
        .await?
        .appends(&filters)
        .map(song_to_summary);

    Ok(Json(songs))
}

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Json<CatalogSongDetail>> {
    let is_published = Song::status.eq("published") & Song::published_at.is_not_null();
    let song = Song::query()
        .with(Song::midi_assets)
        .filter(Song::slug.eq(&slug) & is_published)
        .first()
        .await?
        .or_abort(404)?;

    let assets: Vec<MidiAssetSummary> = song
        .midi_assets
        .try_loaded()
        .map(|list| list.iter().map(MidiAssetSummary::from).collect())
        .unwrap_or_default();

    let primary_asset = song
        .midi_assets
        .try_loaded()
        .and_then(|list| list.iter().find(|asset| asset.is_primary))
        .map(MidiAssetSummary::from)
        .or_abort(404)?;

    Ok(Json(CatalogSongDetail {
        slug: song.slug,
        title: song.title,
        composer: song.composer,
        arranger: song.arranger,
        catalog_ref: song.catalog_ref,
        difficulty_tier: song.difficulty_tier,
        default_bpm: song.default_bpm,
        time_signature: song.time_signature,
        key_signature: song.key_signature,
        duration_ms: song.duration_ms,
        has_left_hand: song.has_left_hand,
        has_right_hand: song.has_right_hand,
        composition_license_spdx: song.composition_license_spdx,
        composition_source_name: song.composition_source_name,
        composition_source_url: song.composition_source_url,
        composition_attribution: song.composition_attribution,
        manifest_version: song.manifest_version,
        published_at: song.published_at,
        primary_asset,
        assets,
    }))
}

fn song_to_summary(song: Song) -> CatalogSongSummary {
    let primary_asset = song
        .midi_assets
        .try_loaded()
        .and_then(|list| list.iter().find(|asset| asset.is_primary))
        .map(MidiAssetSummary::from);

    CatalogSongSummary {
        slug: song.slug,
        title: song.title,
        composer: song.composer,
        arranger: song.arranger,
        catalog_ref: song.catalog_ref,
        difficulty_tier: song.difficulty_tier,
        default_bpm: song.default_bpm,
        time_signature: song.time_signature,
        key_signature: song.key_signature,
        duration_ms: song.duration_ms,
        has_left_hand: song.has_left_hand,
        has_right_hand: song.has_right_hand,
        composition_license_spdx: song.composition_license_spdx,
        manifest_version: song.manifest_version,
        published_at: song.published_at,
        primary_asset,
    }
}
