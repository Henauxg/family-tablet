use dioxus::prelude::*;
use family_tablet_model::{Contact, ContactDraft, MAX_CONTACTS, Member};
use family_tablet_screen::STYLE as SCREEN_STYLE;

use crate::api;
use crate::app::{Session, note_error};
use crate::contact_form::ContactForm;
use crate::contact_tile::ContactTile;
use crate::icon::{Icon, Shape};
use crate::texts::AdminTexts;

#[component]
pub fn ContactsPage() -> Element {
    let texts = AdminTexts::of_reader();
    let session: Signal<Session> = use_context();
    let mut contacts: Signal<Option<Vec<Contact>>> = use_signal(|| None);
    let mut members: Signal<Vec<Member>> = use_signal(Vec::new);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);
    let mut is_adding = use_signal(|| false);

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
        load().await;
    });

    let add = move |draft: ContactDraft| async move {
        match api::add_contact(&draft).await {
            Ok(()) => {
                problem.set(None);
                is_adding.set(false);
                load().await;
            }
            Err(error) => problem.set(Some(note_error(session, error))),
        }
    };
    let count = contacts.read().as_ref().map_or(0, Vec::len);
    rsx! {
        document::Stylesheet { href: SCREEN_STYLE }
        header { class: "page-head",
            h1 { {texts.pages.contacts} }
            p { class: "hint", {(texts.contacts.count)(count, MAX_CONTACTS)} }
        }
        if let Some(problem) = problem() {
            p { class: "problem", role: "alert", "{problem}" }
        }
        if let Some(contacts) = contacts() {
            div { class: "contact-tiles",
                for contact in contacts {
                    ContactTile {
                        key: "{contact.id.get()}",
                        contact,
                        members: members(),
                        on_change: move |()| load(),
                    }
                }
                if count < MAX_CONTACTS {
                    if is_adding() {
                        section { class: "card contact-tile",
                            h2 { {texts.contacts.new} }
                            p { class: "hint", {texts.contacts.needs_account} }
                            ContactForm {
                                id: "new",
                                edited: None,
                                members: members(),
                                on_save: add,
                                on_cancel: move |()| is_adding.set(false),
                            }
                        }
                    } else {
                        button { class: "add-tile", onclick: move |_| is_adding.set(true),
                            Icon { shape: Shape::Plus }
                            {texts.contacts.add}
                        }
                    }
                }
            }
        }
    }
}
