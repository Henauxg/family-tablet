use chrono::Local;
use dioxus::prelude::*;
use family_tablet_model::{ContactCard, Event, EventText, Member};
use family_tablet_screen::{Contact, MessagePanel, STYLE as SCREEN_STYLE};

use crate::api;
use crate::app::{Session, note_error};
use crate::event_fields::{self, EventFields};
use crate::stay::Stay;

/// Adds an event, or changes `edited`. The text is written in the message as the tablet shows it.
#[component]
pub fn EventForm(
    edited: Option<Event>,
    member: Member,
    contacts: Vec<ContactCard>,
    on_done: EventHandler<()>,
) -> Element {
    let session: Signal<Session> = use_context();
    let edited_id = edited.as_ref().map(|event| event.id);
    let author = edited
        .as_ref()
        .map_or(member.name, |event| event.author.clone());
    let mut fields = use_signal(|| match &edited {
        Some(event) => EventFields::from_draft(&event.draft),
        None => EventFields::new(Local::now().naive_local()),
    });
    let mut problem: Signal<Option<String>> = use_signal(|| None);
    let mut is_busy = use_signal(|| false);

    let save = move |event: FormEvent| async move {
        event.prevent_default();
        let draft = match fields.peek().draft(Local::now().naive_local()) {
            Ok(draft) => draft,
            Err(text) => return problem.set(Some(text)),
        };
        is_busy.set(true);
        let answer = match edited_id {
            Some(id) => api::update_event(id, &draft).await,
            None => api::add_event(&draft).await,
        };
        is_busy.set(false);
        match answer {
            Ok(()) => on_done.call(()),
            Err(error) => problem.set(Some(note_error(session, error).to_owned())),
        }
    };

    let now = Local::now().naive_local();
    let characters = fields.read().text.trim().chars().count();
    let period = fields.read().period(now);
    let is_never_shown = period.is_err();
    let sentence = period.map_or_else(
        |text| text,
        |display| event_fields::display_sentence(now, display),
    );
    let stay = fields.read().stay();
    let contacts: Vec<Contact> = contacts.into_iter().map(Contact::from).collect();

    rsx! {
        document::Stylesheet { href: SCREEN_STYLE }
        form { class: "card editor", onsubmit: save,
            h2 { if edited_id.is_some() { "Modifier le message" } else { "Nouveau message" } }
            div { class: "poster",
                MessagePanel { heading: fields.read().heading(now), author, contacts,
                    div { class: "writing",
                        // It has the text's size, which a text area does not take by itself.
                        div { class: "text-size", "aria-hidden": "true", "{fields.read().text} " }
                        textarea {
                            "aria-label": "Message",
                            "aria-describedby": "characters",
                            placeholder: "Écrivez votre message ici…",
                            value: "{fields.read().text}",
                            oninput: move |event| fields.write().set_text(&event.value()),
                            onmounted: move |event| async move {
                                if edited_id.is_some() {
                                    // Without the focus, the field still works.
                                    let _ = event.set_focus(true).await;
                                }
                            },
                        }
                    }
                }
            }
            p {
                id: "characters",
                class: "hint count",
                class: if characters > EventText::MAX_CHARACTERS { "over" },
                "{characters} caractères sur {EventText::MAX_CHARACTERS}"
            }
            div { class: "pair",
                div {
                    label { r#for: "day", "Jour" }
                    input {
                        id: "day",
                        r#type: "date",
                        value: "{fields.read().day()}",
                        oninput: move |event| {
                            fields.write().set_day(event.value(), Local::now().naive_local());
                        },
                    }
                }
                div {
                    label { r#for: "appears", "Apparaît" }
                    input {
                        id: "appears",
                        r#type: "datetime-local",
                        value: "{fields.read().appears_at()}",
                        oninput: move |event| fields.write().set_appears_at(event.value()),
                    }
                }
                div {
                    label { r#for: "stay", "Disparaît" }
                    select {
                        id: "stay",
                        oninput: move |event| {
                            let chosen = Stay::ALL.into_iter().find(|stay| stay.label() == event.value());
                            fields.write().set_stay(chosen);
                        },
                        for choice in Stay::ALL {
                            option {
                                value: choice.label(),
                                selected: stay == Some(choice),
                                "{choice.label()}"
                            }
                        }
                        option { value: "", selected: stay.is_none(), "Une date précise…" }
                    }
                }
                if stay.is_none() {
                    div {
                        label { r#for: "disappears", "Date précise" }
                        input {
                            id: "disappears",
                            r#type: "datetime-local",
                            "aria-invalid": is_never_shown,
                            value: "{fields.read().disappears_at()}",
                            oninput: move |event| fields.write().set_disappears_at(event.value()),
                        }
                    }
                }
            }
            p {
                class: if is_never_shown { "problem" } else { "sentence" },
                role: "status",
                "{sentence}"
            }
            if let Some(problem) = problem() {
                p { class: "problem", role: "alert", "{problem}" }
            }
            div { class: "actions",
                button { class: "primary", r#type: "submit", disabled: is_busy() || is_never_shown, "Enregistrer" }
                if edited_id.is_some() {
                    button { r#type: "button", onclick: move |_| on_done.call(()), "Annuler" }
                }
            }
        }
    }
}
