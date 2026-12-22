use dioxus::html::FileData;
use dioxus::prelude::*;
use family_tablet_model::{Caption, Photo, PhotoId, paths};

use crate::api::{self, ApiError};
use crate::app::{Session, note_error};
use crate::photo_interval_choice::PhotoIntervalChoice;

pub const ACCEPTED_FILES: &str = "image/jpeg,image/png,image/webp";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Upload {
    current: usize,
    count: usize,
}

#[component]
pub fn PhotosPage() -> Element {
    let session: Signal<Session> = use_context();
    let mut photos: Signal<Option<Vec<Photo>>> = use_signal(|| None);
    let mut upload: Signal<Option<Upload>> = use_signal(|| None);
    let mut problems: Signal<Vec<String>> = use_signal(Vec::new);

    let load = move || async move {
        match api::photos().await {
            Ok(list) => photos.set(Some(list)),
            Err(error) => problems.push(note_error(session, error).to_owned()),
        }
    };
    use_future(load);

    let on_choose = move |event: FormEvent| async move {
        let files = event.files();
        let count = files.len();
        problems.set(Vec::new());
        for (index, file) in files.into_iter().enumerate() {
            let current = index + 1;
            upload.set(Some(Upload { current, count }));
            match send(&file).await {
                Ok(()) => load().await,
                Err(ApiError::Refused) => problems.push(format!(
                    "« {} » n’est pas une photo lisible, ou dépasse 25 Mo.",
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
    rsx! {
        section { class: "card",
            h2 { "Ajouter des photos" }
            if let Some(Upload { current, count }) = upload() {
                p { class: "sentence", role: "status", "Envoi de la photo {current} sur {count}…" }
            } else {
                label { r#for: "photos", "Photos JPEG, PNG ou WebP" }
                input {
                    id: "photos",
                    r#type: "file",
                    accept: ACCEPTED_FILES,
                    multiple: true,
                    onchange: on_choose,
                }
            }
            p { class: "hint", "Le lieu et la date enregistrés dans les photos sont effacés à l’envoi." }
            for problem in problems() {
                p { class: "problem", role: "alert", "{problem}" }
            }
        }
        PhotoIntervalChoice {}
        if let Some(photos) = photos() {
            section { class: "events",
                h2 { "Photos de la tablette ({photos.len()})" }
                if photos.is_empty() {
                    p { class: "hint", "Aucune photo pour l’instant : la tablette montre l’horloge seule." }
                }
                div { class: "photos",
                    for photo in photos.into_iter().rev() {
                        PhotoCard { key: "{photo.id.get()}", photo, on_remove }
                    }
                }
            }
        }
    }
}

async fn send(file: &FileData) -> Result<(), ApiError> {
    let bytes = file.read_bytes().await.map_err(|_| ApiError::Refused)?;
    api::add_photo(&bytes).await
}

#[component]
fn PhotoCard(photo: Photo, on_remove: EventHandler<PhotoId>) -> Element {
    let session: Signal<Session> = use_context();
    let id = photo.id;
    let mut is_confirming = use_signal(|| false);
    let mut saved: Signal<Option<Result<(), String>>> = use_signal(|| None);

    let save_caption = move |event: FormEvent| async move {
        let Ok(caption) = Caption::try_new(&event.value()) else {
            let limit = Caption::MAX_CHARACTERS;
            return saved.set(Some(Err(format!("{limit} caractères au plus."))));
        };
        let answer = api::set_caption(id, &caption).await;
        saved.set(Some(
            answer.map_err(|error| note_error(session, error).to_owned()),
        ));
    };
    rsx! {
        article { class: "card",
            img { src: paths::photo_image(id), alt: photo.caption.as_str(), loading: "lazy" }
            label { r#for: "caption-{id.get()}", "Légende" }
            input {
                id: "caption-{id.get()}",
                initial_value: photo.caption.as_str(),
                maxlength: Caption::MAX_CHARACTERS as i64,
                placeholder: "Facultative",
                oninput: move |_| saved.set(None),
                onchange: save_caption,
            }
            match saved() {
                Some(Ok(())) => rsx! { p { class: "sentence", role: "status", "Légende enregistrée." } },
                Some(Err(problem)) => rsx! { p { class: "problem", role: "alert", "{problem}" } },
                None => rsx! {},
            }
            div { class: "actions",
                if is_confirming() {
                    button { class: "danger", onclick: move |_| on_remove.call(id), "Supprimer pour de bon" }
                    button { onclick: move |_| is_confirming.set(false), "Garder" }
                } else {
                    button { onclick: move |_| is_confirming.set(true), "Supprimer" }
                }
            }
        }
    }
}
