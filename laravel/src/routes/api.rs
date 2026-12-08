use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{catalog_manifest, catalog_song_midi, catalog_songs};

pub const CATALOG_READ_RATE_LIMIT_PER_MIN: u32 = 120;
pub const CATALOG_MIDI_RATE_LIMIT_PER_MIN: u32 = 60;

pub fn routes(route: &mut Router) {
    route.get("/version", async || {
        let payload = json!({ "laravel": laravel::VERSION });
        Json(payload)
    });

    route.prefix("/v1/catalog").group(|route| {
        let read_mw = Throttle::per_minute(CATALOG_READ_RATE_LIMIT_PER_MIN).bucket("catalog-read");
        let midi_mw = Throttle::per_minute(CATALOG_MIDI_RATE_LIMIT_PER_MIN).bucket("catalog-midi");

        route.middleware(read_mw).group(|route| {
            route.get("/songs", catalog_songs::index);
            route.get("/songs/{slug}", catalog_songs::show);
            route.get("/manifest", catalog_manifest::show);
        });

        route
            .get("/songs/{slug}/midi", catalog_song_midi::show)
            .middleware(midi_mw);
    });

    route.fallback(async || laravel::abort(404));
}
