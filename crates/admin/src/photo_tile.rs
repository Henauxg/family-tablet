use dioxus::prelude::*;
use family_tablet_model::{Caption, Photo, PhotoId, paths};

use crate::api;
use crate::app::{Session, note_error};

const PENCIL: &str = "m4 20 1-4L16.5 4.5a2 2 0 0 1 3 3L8 19z";
const BIN: &str = "M5 7h14M10 7V4h4v3M7 7l1 13h8l1-13M10.5 11v5M13.5 11v5";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TileMode {
    Shown,
    Captioned,
    AboutToGo,
}

/// A photo with its caption on it, as on the tablet.
#[component]
pub fn PhotoTile(photo: Photo, is_on_screen: bool, on_remove: EventHandler<PhotoId>) -> Element {
    let session: Signal<Session> = use_context();
    let id = photo.id;
    let mut mode = use_signal(|| TileMode::Shown);
    let mut caption = use_signal(|| photo.caption.clone());
    let mut typed = use_signal(String::new);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);

    let write = move |_| {
        typed.set(caption.peek().as_str().to_owned());
        mode.set(TileMode::Captioned);
    };
    let save = move || async move {
        // Leaving the field and the Enter key both save: the second finds nothing to do.
        if mode() != TileMode::Captioned {
            return;
        }
        // The field takes no more characters than a caption has.
        let Ok(new) = Caption::try_new(&typed.peek()) else {
            return;
        };
        mode.set(TileMode::Shown);
        if new == *caption.peek() {
            return;
        }
        match api::set_caption(id, &new).await {
            Ok(()) => {
                caption.set(new);
                problem.set(None);
            }
            Err(error) => problem.set(Some(note_error(session, error))),
        }
    };
    rsx! {
        article { class: "photo-tile",
            img { src: paths::photo_image(id), alt: "{caption.read().as_str()}", loading: "lazy" }
            if is_on_screen {
                p { class: "on-screen", "À l’écran" }
            }
            if let Some(problem) = problem() {
                p { class: "problem", role: "alert", "{problem}" }
            }
            match mode() {
                TileMode::Shown => rsx! {
                    div { class: "tools",
                        button { "aria-label": "Modifier la légende", title: "Modifier la légende", onclick: write,
                            Icon { path: PENCIL }
                        }
                        button {
                            "aria-label": "Supprimer la photo",
                            title: "Supprimer la photo",
                            onclick: move |_| mode.set(TileMode::AboutToGo),
                            Icon { path: BIN }
                        }
                    }
                    button { class: "caption", onclick: write,
                        if caption.read().as_str().is_empty() {
                            em { "+ Ajouter une légende" }
                        } else {
                            "{caption.read().as_str()}"
                        }
                    }
                },
                TileMode::Captioned => rsx! {
                    form {
                        class: "caption",
                        onsubmit: move |event: FormEvent| {
                            event.prevent_default();
                            save()
                        },
                        input {
                            "aria-label": "Légende",
                            value: "{typed}",
                            maxlength: Caption::MAX_CHARACTERS as i64,
                            placeholder: "Légende",
                            autocomplete: "off",
                            oninput: move |event| typed.set(event.value()),
                            onkeydown: move |event| {
                                if event.key() == Key::Escape {
                                    mode.set(TileMode::Shown);
                                }
                            },
                            onblur: move |_| save(),
                            onmounted: move |event| async move {
                                // Without the focus, the field still works.
                                let _ = event.set_focus(true).await;
                            },
                        }
                    }
                },
                TileMode::AboutToGo => rsx! {
                    div { class: "confirm",
                        p { "Supprimer cette photo ?" }
                        div {
                            button { class: "danger", onclick: move |_| on_remove.call(id), "Supprimer" }
                            button { onclick: move |_| mode.set(TileMode::Shown), "Garder" }
                        }
                    }
                },
            }
        }
    }
}

#[component]
fn Icon(path: &'static str) -> Element {
    rsx! {
        svg { class: "icon", view_box: "0 0 24 24", "aria-hidden": "true",
            path { d: path }
        }
    }
}
