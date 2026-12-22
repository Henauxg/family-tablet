use dioxus::prelude::*;
use family_tablet_model::{Caption, Photo, PhotoId, paths};

use crate::api;
use crate::app::{Session, note_error};
use crate::icon::{Icon, Shape};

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
                        button { class: "icon-button", "aria-label": "Modifier la légende", title: "Modifier la légende", onclick: write,
                            Icon { shape: Shape::Pencil }
                        }
                        button {
                            class: "icon-button",
                            "aria-label": "Supprimer la photo",
                            title: "Supprimer la photo",
                            onclick: move |_| mode.set(TileMode::AboutToGo),
                            Icon { shape: Shape::Bin }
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
