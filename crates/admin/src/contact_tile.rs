use dioxus::html::FileData;
use dioxus::prelude::*;
use family_tablet_model::{
    Contact, ContactCard, ContactDraft, ContactId, FaceFrame, Member, paths,
};
use family_tablet_screen::{Contact as ScreenContact, Face};

use crate::api::{self, ApiError};
use crate::app::{Session, note_error};
use crate::contact_form::ContactForm;
use crate::photo_file;
use crate::photo_framer::PhotoFramer;
use crate::photo_picker::ACCEPTED_FILES;
use crate::texts::AdminTexts;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TileMode {
    Shown,
    Edited,
    AboutToGo,
}

/// A photo whose part for the face is being chosen.
#[derive(Debug, Clone, PartialEq)]
struct FramedPhoto {
    image: String,
    start: FaceFrame,
    /// The new photo, or `None` for the one that the server has.
    file: Option<FileData>,
}

/// A contact's face, name and account, which its button changes.
#[component]
pub fn ContactTile(contact: Contact, members: Vec<Member>, on_change: EventHandler<()>) -> Element {
    let texts = AdminTexts::of_reader();
    let session: Signal<Session> = use_context();
    let mut mode = use_signal(|| TileMode::Shown);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);
    let mut framed: Signal<Option<FramedPhoto>> = use_signal(|| None);
    let mut is_saving = use_signal(|| false);
    let id: ContactId = contact.id;

    let mut note = move |answer: Result<(), ApiError>| match answer {
        Ok(()) => {
            problem.set(None);
            on_change.call(());
        }
        Err(error) => problem.set(Some(note_error(session, error))),
    };
    let choose_photo = move |event: FormEvent| async move {
        let Some(file) = event.files().into_iter().next() else {
            return;
        };
        let Some(image) = photo_file::address(&file).await else {
            return problem.set(Some(texts.contacts.unreadable_photo));
        };
        problem.set(None);
        framed.set(Some(FramedPhoto {
            image,
            start: FaceFrame::MIDDLE,
            file: Some(file),
        }));
    };
    let send_photo = move |file: Option<FileData>, frame: FaceFrame| async move {
        let Some(file) = file else {
            return note(api::set_contact_frame(id, frame).await);
        };
        let Ok(bytes) = file.read_bytes().await else {
            return problem.set(Some(texts.contacts.unreadable_photo));
        };
        match api::set_contact_photo(id, &bytes, frame).await {
            Err(ApiError::Refused) => {
                problem.set(Some(texts.contacts.refused_photo));
            }
            answer => note(answer),
        }
    };
    let save_photo = move |frame: FaceFrame| async move {
        let file = framed.peek().as_ref().and_then(|photo| photo.file.clone());
        is_saving.set(true);
        send_photo(file, frame).await;
        is_saving.set(false);
        if problem.peek().is_none() {
            framed.set(None);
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
    let kept_photo = contact
        .face
        .zip(contact.frame)
        .map(|(version, start)| FramedPhoto {
            image: paths::contact_photo(id, version),
            start,
            file: None,
        });
    let face = ScreenContact::from(ContactCard::from(contact.clone()));
    let name = contact.draft.name.as_str().to_owned();
    rsx! {
        article { class: "card contact-tile",
            if framed.read().is_none() {
                Face { contact: face }
            }
            match mode() {
                TileMode::Shown => rsx! {
                    h2 { "{name}" }
                    if let Some(account) = account {
                        p { class: "hint", {(texts.contacts.rings_on)(&account)} }
                    }
                    button { onclick: move |_| mode.set(TileMode::Edited), {texts.common.edit} }
                },
                TileMode::Edited => rsx! {
                    if let Some(photo) = framed() {
                        PhotoFramer {
                            id: "photo-{id.get()}",
                            image: photo.image,
                            start: photo.start,
                            is_saving: is_saving(),
                            on_save: save_photo,
                            on_cancel: move |()| {
                                problem.set(None);
                                framed.set(None);
                            },
                            on_unreadable: move |()| {
                                problem.set(Some(texts.contacts.unreadable_photo));
                                framed.set(None);
                            },
                        }
                    } else {
                        label { class: "file-button",
                            input { r#type: "file", accept: ACCEPTED_FILES, onchange: choose_photo }
                            if contact.face.is_some() { {texts.contacts.change_photo} } else { {texts.contacts.add_photo} }
                        }
                        if let Some(photo) = kept_photo {
                            button { onclick: move |_| framed.set(Some(photo.clone())),
                                {texts.contacts.adjust_photo}
                            }
                        }
                    }
                    // Hidden, the form keeps what was typed.
                    div { class: "fields", hidden: framed.read().is_some(),
                        ContactForm {
                            id: "contact-{id.get()}",
                            edited: contact.draft,
                            members,
                            on_save: save,
                            on_cancel: move |()| mode.set(TileMode::Shown),
                        }
                        button { class: "remove", onclick: move |_| mode.set(TileMode::AboutToGo),
                            {texts.contacts.delete}
                        }
                    }
                },
                TileMode::AboutToGo => rsx! {
                    p { {(texts.contacts.confirm_delete)(&name)} }
                    div { class: "actions",
                        button {
                            class: "danger",
                            onclick: move |_| async move { note(api::remove_contact(id).await) },
                            {texts.common.delete}
                        }
                        button { onclick: move |_| mode.set(TileMode::Shown), {texts.common.keep} }
                    }
                },
            }
            if let Some(problem) = problem() {
                p { class: "problem", role: "alert", "{problem}" }
            }
        }
    }
}
