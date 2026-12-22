use dioxus::prelude::*;
use family_tablet_model::{
    Contact, ContactCard, ContactDraft, ContactId, MAX_CONTACTS, Member, PhoneNumber, PhoneService,
};
use family_tablet_screen::{Contact as ScreenContact, Face, STYLE as SCREEN_STYLE};

use crate::api::{self, ApiError};
use crate::app::{Session, note_error};
use crate::contact_form::ContactForm;
use crate::photo_picker::ACCEPTED_FILES;

#[component]
pub fn ContactsPage() -> Element {
    let session: Signal<Session> = use_context();
    let mut contacts: Signal<Option<Vec<Contact>>> = use_signal(|| None);
    let mut members: Signal<Vec<Member>> = use_signal(Vec::new);
    let mut phone_service = use_signal(|| PhoneService::NotSetUp);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);
    // A new number gives a new form, with empty fields.
    let mut form_number = use_signal(|| 0_u32);

    let load = move || async move {
        match api::contacts().await {
            Ok(list) => contacts.set(Some(list)),
            Err(error) => problem.set(Some(note_error(session, error))),
        }
    };
    use_future(move || async move {
        match api::members().await {
            Ok(list) => members.set(list),
            Err(error) => return problem.set(Some(note_error(session, error))),
        }
        // Without an answer, the page only lacks the numbers.
        if let Ok(service) = api::phone_service().await {
            phone_service.set(service);
        }
        load().await;
    });

    let add = move |draft: ContactDraft| async move {
        match api::add_contact(&draft).await {
            Ok(()) => {
                problem.set(None);
                form_number += 1;
                load().await;
            }
            Err(error) => problem.set(Some(note_error(session, error))),
        }
    };
    let count = contacts.read().as_ref().map_or(0, Vec::len);
    rsx! {
        document::Stylesheet { href: SCREEN_STYLE }
        if let Some(problem) = problem() {
            p { class: "problem", role: "alert", "{problem}" }
        }
        if let Some(contacts) = contacts() {
            section { class: "events first",
                h2 { "Contacts de la tablette ({count} sur {MAX_CONTACTS})" }
                if contacts.is_empty() {
                    p { class: "hint", "Aucun contact : la tablette ne montre pas de bouton d’appel." }
                }
                for contact in contacts {
                    ContactRow {
                        key: "{contact.id.get()}",
                        contact,
                        members: members(),
                        phone_service: phone_service(),
                        on_change: move |()| load(),
                    }
                }
            }
            if count < MAX_CONTACTS {
                section { class: "card",
                    h2 { "Ajouter un contact" }
                    for number in [form_number()] {
                        ContactForm {
                            key: "{number}",
                            id: "new",
                            edited: None,
                            members: members(),
                            phone_service: phone_service(),
                            on_save: add,
                        }
                    }
                }
            } else {
                p { class: "hint", "Pour garder de grands boutons, la tablette montre {MAX_CONTACTS} contacts au plus." }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RowMode {
    Shown,
    Edited,
    AboutToGo,
}

#[component]
fn ContactRow(
    contact: Contact,
    members: Vec<Member>,
    phone_service: PhoneService,
    on_change: EventHandler<()>,
) -> Element {
    let session: Signal<Session> = use_context();
    let mut mode = use_signal(|| RowMode::Shown);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);
    let id: ContactId = contact.id;

    let mut finish = move |answer: Result<(), ApiError>| match answer {
        Ok(()) => {
            problem.set(None);
            mode.set(RowMode::Shown);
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
            answer => finish(answer),
        }
    };
    let account = members
        .iter()
        .find(|member| contact.draft.member == Some(member.id));
    let phone = contact.draft.phone.as_ref().map(PhoneNumber::readable);
    let face = ScreenContact::from(ContactCard::from(contact.clone()));
    rsx! {
        article { class: "card contact-row",
            Face { contact: face }
            if mode() == RowMode::Edited {
                ContactForm {
                    id: "contact-{id.get()}",
                    edited: contact.draft,
                    members,
                    phone_service,
                    on_save: move |draft: ContactDraft| async move {
                        finish(api::update_contact(id, &draft).await);
                    },
                    on_cancel: move |()| mode.set(RowMode::Shown),
                }
            } else {
                div {
                    h3 { "{contact.draft.name.as_str()}" }
                    if let Some(account) = account {
                        p { "Sonne sur les pages ouvertes par le compte « {account.name} »." }
                    } else if let (Some(phone), PhoneService::Ready) = (phone, phone_service) {
                        p { "Sonne au {phone}." }
                    } else {
                        p { class: "problem", "La tablette ne peut pas l’appeler : choisissez un compte." }
                    }
                }
                div { class: "actions",
                    if mode() == RowMode::AboutToGo {
                        button {
                            class: "danger",
                            onclick: move |_| async move { finish(api::remove_contact(id).await) },
                            "Supprimer pour de bon"
                        }
                        button { onclick: move |_| mode.set(RowMode::Shown), "Garder" }
                    } else {
                        label { class: "file-button",
                            input { r#type: "file", accept: ACCEPTED_FILES, onchange: choose_face }
                            if contact.face.is_some() { "Changer la photo" } else { "Ajouter une photo" }
                        }
                        button { onclick: move |_| mode.set(RowMode::Edited), "Modifier" }
                        button { onclick: move |_| mode.set(RowMode::AboutToGo), "Supprimer" }
                    }
                }
            }
            if let Some(problem) = problem() {
                p { class: "problem", role: "alert", "{problem}" }
            }
        }
    }
}
