use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::MidiAsset;

#[model]
pub struct Song {
    pub id: u64,
    pub slug: String,
    pub title: String,
    pub composer: String,
    pub arranger: Option<String>,
    pub catalog_ref: Option<String>,
    #[default]
    pub difficulty_tier: i16,
    #[default]
    pub default_bpm: i32,
    #[default]
    pub time_signature: String,
    pub key_signature: Option<String>,
    #[default]
    pub duration_ms: i64,
    #[default]
    pub has_left_hand: bool,
    #[default]
    pub has_right_hand: bool,
    #[default]
    pub status: String,
    pub composition_license_spdx: String,
    pub composition_source_name: String,
    pub composition_source_url: Option<String>,
    pub composition_attribution: Option<String>,
    pub manifest_version: String,
    pub license_verified_at: Option<Timestamp>,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub midi_assets: HasMany<MidiAsset>,
}

impl Song {
    pub fn is_published(&self) -> bool {
        self.status == "published" && self.published_at.is_some()
    }
}

#[factory(Song)]
pub struct SongFactory;

impl SongFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Song> {
        let slug = format!("piece-{}", fake.unique().number::<u32>(10_000..999_999));

        create!(Song {
            slug,
            title: fake.sentence(),
            composer: fake.name(),
            arranger: None::<String>,
            catalog_ref: None::<String>,
            difficulty_tier: 2_i16,
            default_bpm: 120_i32,
            time_signature: "4/4",
            key_signature: Some("C Major".to_string()),
            duration_ms: 90_000_i64,
            has_left_hand: true,
            has_right_hand: true,
            status: "published",
            composition_license_spdx: "PDM-1.0",
            composition_source_name: "Public Domain Synthetic Fixture",
            composition_source_url: None::<String>,
            composition_attribution: None::<String>,
            manifest_version: "2026-12-08.1",
            license_verified_at: Some(laravel::now()),
            published_at: Some(laravel::now()),
        })
    }

    pub fn draft(self) -> Self {
        self.state(|song, _| song.status("draft").published_at(None::<Timestamp>))
    }

    pub fn archived(self) -> Self {
        self.state(|song, _| song.status("archived"))
    }

    pub fn with_difficulty(self, tier: i16) -> Self {
        self.state(move |song, _| song.difficulty_tier(tier))
    }
}
