use laravel::db::{AnyTransaction, Driver, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("midi_assets", |table| {
            table.id();
            table
                .foreign_id("song_id")
                .constrained()
                .cascade_on_delete();
            table.string("file_sha256").length(64).unique();
            table.string("chart_fingerprint").length(64).index();
            table.small_integer("fingerprint_version").default(1);
            table.big_integer("file_size_bytes");
            table.small_integer("smf_format").default(1);
            table.integer("ticks_per_quarter").default(480);
            table.small_integer("track_count").default(1);
            table.integer("note_count").default(0);
            table.string("storage_disk").length(32).default("catalog");
            table.string("storage_key");
            table.boolean("is_primary").default(false);
            table.string("midi_license_spdx").length(32);
            table.string("midi_source_name");
            table.string("midi_source_url").nullable();
            table.text("midi_attribution").nullable();
            table.timestamp("midi_license_verified_at").nullable();
            table.timestamps();

            table.check(
                "midi_assets_fingerprint_version_check",
                col("fingerprint_version").gt(0),
            );
            table.check(
                "midi_assets_file_size_bytes_check",
                col("file_size_bytes").gt(0) & col("file_size_bytes").le(1_048_576),
            );
            table.check(
                "midi_assets_smf_format_check",
                col("smf_format").eq(0) | col("smf_format").eq(1),
            );
            table.check(
                "midi_assets_ticks_per_quarter_check",
                col("ticks_per_quarter").gt(0),
            );
            table.check("midi_assets_track_count_check", col("track_count").gt(0));
            table.check("midi_assets_note_count_check", col("note_count").ge(0));
            table.check(
                "midi_assets_midi_license_spdx_check",
                col("midi_license_spdx").eq("CC0-1.0") | col("midi_license_spdx").eq("PDM-1.0"),
            );

            table.index(["song_id", "is_primary"]);
        })
        .await?;

    if matches!(tx.driver(), Driver::Postgres | Driver::Sqlite) {
        tx.query(
            "CREATE UNIQUE INDEX midi_assets_song_primary_unique ON midi_assets (song_id) WHERE is_primary = TRUE",
        )
        .statement()
        .await?;
    }

    Ok(())
}
