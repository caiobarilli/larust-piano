use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Song;
use crate::support::catalog::CATALOG_DISK;
use crate::support::sha256::sha256_hex;

#[model]
pub struct MidiAsset {
    pub id: u64,
    pub song_id: u64,
    pub file_sha256: String,
    pub chart_fingerprint: String,
    #[default]
    pub fingerprint_version: i16,
    pub file_size_bytes: i64,
    #[default]
    pub smf_format: i16,
    #[default]
    pub ticks_per_quarter: i32,
    #[default]
    pub track_count: i16,
    #[default]
    pub note_count: i32,
    #[default]
    pub storage_disk: String,
    pub storage_key: String,
    #[default]
    pub is_primary: bool,
    pub midi_license_spdx: String,
    pub midi_source_name: String,
    pub midi_source_url: Option<String>,
    pub midi_attribution: Option<String>,
    pub midi_license_verified_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub song: BelongsTo<Song>,
}

#[factory(MidiAsset)]
pub struct MidiAssetFactory;

impl MidiAssetFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<MidiAsset> {
        let seed = fake.unique().number::<u64>(1..u64::MAX);
        let file_sha256 = sha256_hex(format!("synthetic-midi-{seed}").as_bytes());
        let chart_fingerprint = sha256_hex(format!("synthetic-chart-{seed}").as_bytes());
        let storage_key = format!("synthetic/{file_sha256}.mid");

        create!(MidiAsset {
            song: Song::factory(),
            file_sha256,
            chart_fingerprint,
            fingerprint_version: 1_i16,
            file_size_bytes: 32_i64,
            smf_format: 1_i16,
            ticks_per_quarter: 480_i32,
            track_count: 1_i16,
            note_count: 1_i32,
            storage_disk: CATALOG_DISK,
            storage_key,
            is_primary: true,
            midi_license_spdx: "CC0-1.0",
            midi_source_name: "Synthetic Test MIDI Fixture",
            midi_source_url: None::<String>,
            midi_attribution: None::<String>,
            midi_license_verified_at: Some(laravel::now()),
        })
    }

    pub fn primary(self) -> Self {
        self.state(|asset, _| asset.is_primary(true))
    }

    pub fn secondary(self) -> Self {
        self.state(|asset, _| asset.is_primary(false))
    }
}
