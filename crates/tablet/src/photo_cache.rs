use std::collections::HashSet;

use dioxus::prelude::*;
use family_tablet_model::{Photo, PhotoId, paths};
use gloo_net::http::Request;

/// Loads each new photo into the browser's cache before its turn, for when the network is down.
pub async fn fill(photos: Vec<Photo>, mut cached: Signal<HashSet<PhotoId>>) {
    for photo in photos {
        if cached.peek().contains(&photo.id) {
            continue;
        }
        let Ok(answer) = Request::get(&paths::photo_image(photo.id)).send().await else {
            continue;
        };
        // The browser keeps an image only once it is read to its end.
        if answer.ok() && answer.binary().await.is_ok() {
            cached.write().insert(photo.id);
        }
    }
}
