use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{catalog_manifest, catalog_song_midi, catalog_songs};

pub fn routes(route: &mut Router) {
    route.get("/version", async || {
        let payload = json!({ "laravel": laravel::VERSION });
        Json(payload)
    });

    route.prefix("/v1/catalog").group(|route| {
        route.get("/songs", catalog_songs::index);
        route.get("/songs/{slug}", catalog_songs::show);
        route.get("/songs/{slug}/midi", catalog_song_midi::show);
        route.get("/manifest", catalog_manifest::show);
    });

    route.fallback(async || laravel::abort(404));
}
