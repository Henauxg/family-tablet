use dioxus::prelude::*;
use family_tablet_model::{Contact, ContactCard, ContactDraft, ContactId, Member};
use family_tablet_screen::{Contact as ScreenContact, Face};

use crate::api::{self, ApiError};
use crate::app::{Session, note_error};
use crate::contact_form::ContactForm;
use crate::photo_picker::ACCEPTED_FILES;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TileMode {
    Shown,
    Edited,
    AboutToGo,
}

/// A contact's face, name and account, which its button changes.
#[component]
pub fn ContactTile(contact: Contact, members: Vec<Member>, on_change: EventHandler<()>) -> Element {
    let session: Signal<Session> = use_context();
    let mut mode = use_signal(|| TileMode::Shown);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);
    let id: ContactId = contact.id;

    let mut note = move |answer: Result<(), ApiError>| match answer {
        Ok(()) => {
            problem.set(None);
            on_change.call(());
        }
        Err(error) => problem.set(Some(note_error(session, error))),
    };
    let choose_face = move |event: FormEvent| async move {
        let Some(file) = event.files().into_iter().next() else {
            return;
        };
        let Ok(bytes) = file.read_bytes().await else {
            return problem.set(Some("Cette photo ne peut pas être lue."));
        };
        match api::set_face(id, &bytes).await {
            Err(ApiError::Refused) => {
                problem.set(Some(
                    "Ce fichier n’est pas une photo lisible, ou dépasse 25 Mo.",
                ));
            }
            answer => note(answer),
        }
    };
    let save = move |draft: ContactDraft| async move {
        let answer = api::update_contact(id, &draft).await;
        if answer.is_ok() {
            mode.set(TileMode::Shown);
        }
        note(answer);
    };
    let account = members
        .iter()
        .find(|member| member.id == contact.draft.member)
        .map(|member| member.name.clone());
    let face = ScreenContact::from(ContactCard::from(contact.clone()));
    let name = contact.draft.name.as_str().to_owned();
    rsx! {
        article { class: "card contact-tile",
            Face { contact: face }
            match mode() {
                TileMode::Shown => rsx! {
                    h2 { "{name}" }
                    if let Some(account) = account {
                        p { class: "hint", "Sonne sur le compte de {account}" }
                    }
                    button { onclick: move |_| mode.set(TileMode::Edited), "Modifier" }
                },
                TileMode::Edited => rsx! {
                    label { class: "file-button",
                        input { r#type: "file", accept: ACCEPTED_FILES, onchange: choose_face }
                        if contact.face.is_some() { "Changer la photo" } else { "Ajouter une photo" }
                    }
                    ContactForm {
                        id: "contact-{id.get()}",
                        edited: contact.draft,
                        members,
                        on_save: save,
                        on_cancel: move |()| mode.set(TileMode::Shown),
                    }
                    button { class: "remove", onclick: move |_| mode.set(TileMode::AboutToGo),
                        "Supprimer ce contact"
                    }
                },
                TileMode::AboutToGo => rsx! {
                    p { "Supprimer {name} de la tablette ?" }
                    div { class: "actions",
                        button {
                            class: "danger",
                            onclick: move |_| async move { note(api::remove_contact(id).await) },
                            "Supprimer"
                        }
                        button { onclick: move |_| mode.set(TileMode::Shown), "Garder" }
                    }
                },
            }
            if let Some(problem) = problem() {
                p { class: "problem", role: "alert", "{problem}" }
            }
        }
    }
}
