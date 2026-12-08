use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("songs", |table| {
            table.id();
            table.string("slug").unique();
            table.string("title");
            table.string("composer").index();
            table.string("arranger").nullable();
            table.string("catalog_ref").nullable();
            table.small_integer("difficulty_tier").default(1);
            table.integer("default_bpm").default(120);
            table.string("time_signature").length(16).default("4/4");
            table.string("key_signature").length(32).nullable();
            table.big_integer("duration_ms").default(0);
            table.boolean("has_left_hand").default(true);
            table.boolean("has_right_hand").default(true);
            table.string("status").length(32).default("draft");
            table.string("composition_license_spdx").length(32);
            table.string("composition_source_name");
            table.string("composition_source_url").nullable();
            table.text("composition_attribution").nullable();
            table.string("manifest_version").length(32);
            table.timestamp("license_verified_at").nullable();
            table.timestamp("published_at").nullable();
            table.timestamps();

            table.check(
                "songs_difficulty_tier_check",
                col("difficulty_tier").ge(1) & col("difficulty_tier").le(5),
            );
            table.check("songs_default_bpm_check", col("default_bpm").gt(0));
            table.check("songs_duration_ms_check", col("duration_ms").ge(0));
            table.check(
                "songs_status_check",
                col("status").eq("draft")
                    | col("status").eq("published")
                    | col("status").eq("archived"),
            );
            table.check(
                "songs_composition_license_spdx_check",
                col("composition_license_spdx").eq("CC0-1.0")
                    | col("composition_license_spdx").eq("PDM-1.0"),
            );

            table.index(["status", "published_at"]);
            table.index(["status", "difficulty_tier"]);
        })
        .await
}
