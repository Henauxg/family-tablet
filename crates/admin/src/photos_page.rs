use dioxus::html::{FileData, HasFileData};
use dioxus::prelude::*;
use family_tablet_model::{Photo, PhotoId};

use crate::api::{self, ApiError};
use crate::app::{Session, note_error};
use crate::live_tablets::use_live_tablets;
use crate::photo_interval_choice::PhotoIntervalChoice;
use crate::photo_picker::PhotoPicker;
use crate::photo_tile::PhotoTile;

const PICTURE: &str = "M5.5 4h13A2.5 2.5 0 0 1 21 6.5v11a2.5 2.5 0 0 1-2.5 2.5h-13A2.5 2.5 0 0 1 3 17.5v-11A2.5 2.5 0 0 1 5.5 4zM4 18l5.5-5 3.5 3 3-2.5 5 4.5M9 8.2a1.8 1.8 0 1 0 0 3.6 1.8 1.8 0 0 0 0-3.6z";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Upload {
    current: usize,
    count: usize,
}

/// The tablet's photos. Files can be dropped anywhere on the page.
#[component]
pub fn PhotosPage() -> Element {
    let session: Signal<Session> = use_context();
    let live = use_live_tablets();
    let mut photos: Signal<Option<Vec<Photo>>> = use_signal(|| None);
    let mut upload: Signal<Option<Upload>> = use_signal(|| None);
    let mut problems: Signal<Vec<String>> = use_signal(Vec::new);
    let mut is_dragged_over = use_signal(|| false);

    let load = move || async move {
        match api::photos().await {
            Ok(list) => photos.set(Some(list)),
            Err(error) => problems.push(note_error(session, error).to_owned()),
        }
    };
    use_future(load);

    let add = move |files: Vec<FileData>| async move {
        if upload.peek().is_some() {
            return;
        }
        let count = files.len();
        problems.set(Vec::new());
        for (index, file) in files.into_iter().enumerate() {
            let current = index + 1;
            upload.set(Some(Upload { current, count }));
            match send(&file).await {
                Ok(()) => load().await,
                Err(ApiError::Refused) => problems.push(format!(
                    "« {} » n’est pas une photo JPEG, PNG ou WebP lisible, ou dépasse 25 Mo.",
                    file.name()
                )),
                Err(error) => {
                    problems.push(note_error(session, error).to_owned());
                    break;
                }
            }
        }
        upload.set(None);
    };
    let on_remove = move |id: PhotoId| async move {
        problems.set(Vec::new());
        match api::remove_photo(id).await {
            Ok(()) => load().await,
            Err(error) => problems.push(note_error(session, error).to_owned()),
        }
    };
    let progress = upload()
        .map(|Upload { current, count }| format!("Envoi de la photo {current} sur {count}…"));

    rsx! {
        section {
            class: "gallery-page",
            class: if is_dragged_over() { "dragged-over" },
            // Without these, the browser opens the file instead.
            ondragover: move |event| {
                event.prevent_default();
                is_dragged_over.set(true);
            },
            ondragleave: move |_| is_dragged_over.set(false),
            ondrop: move |event: DragEvent| {
                event.prevent_default();
                is_dragged_over.set(false);
                add(event.files())
            },
            header {
                h2 { "Photos" }
                match photos.read().as_ref().map(Vec::len) {
                    None | Some(0) => rsx! {},
                    Some(1) => rsx! { span { class: "hint", "1 photo" } },
                    Some(count) => rsx! { span { class: "hint", "{count} photos" } },
                }
                PhotoIntervalChoice {}
            }
            for problem in problems() {
                p { class: "problem", role: "alert", "{problem}" }
            }
            if let Some(photos) = photos() {
                if photos.is_empty() && progress.is_none() {
                    PhotoPicker { class: "empty-gallery", on_choose: add,
                        svg { class: "icon", view_box: "0 0 24 24", "aria-hidden": "true",
                            path { d: PICTURE }
                        }
                        strong { "Aucune photo pour l’instant" }
                        span { class: "hint", "La tablette montre l’horloge seule. Glissez des photos ici, ou choisissez-les." }
                        span { class: "choose", "Choisir des photos" }
                    }
                } else {
                    div { class: "gallery",
                        if let Some(progress) = &progress {
                            p { class: "add-tile", role: "status", "{progress}" }
                        } else {
                            PhotoPicker { class: "add-tile", on_choose: add,
                                span { class: "plus", "+" }
                                "Ajouter des photos"
                                small { "ou glissez-les ici" }
                            }
                        }
                        for photo in photos.into_iter().rev() {
                            PhotoTile {
                                key: "{photo.id.get()}",
                                is_on_screen: live.is_on_screen(photo.id),
                                photo,
                                on_remove,
                            }
                        }
                    }
                }
                p { class: "hint", "Le lieu et la date enregistrés dans les photos sont effacés à l’envoi." }
            }
        }
    }
}

async fn send(file: &FileData) -> Result<(), ApiError> {
    let bytes = file.read_bytes().await.map_err(|_| ApiError::Refused)?;
    api::add_photo(&bytes).await
}
