use dioxus::prelude::*;
use family_tablet_model::{ContactCard, Event, EventText, Language, Member};
use family_tablet_screen::{Contact, MessagePanel, STYLE as SCREEN_STYLE, ScreenTexts, local_time};

use crate::api;
use crate::app::{Session, note_error};
use crate::event_fields::{self, EventFields};
use crate::stay::Stay;
use crate::texts::AdminTexts;

/// Adds an event, or changes `edited`. The text is written in the message as the tablet shows it.
#[component]
pub fn EventForm(
    edited: Option<Event>,
    member: Member,
    contacts: Vec<ContactCard>,
    tablet_language: Language,
    on_done: EventHandler<()>,
) -> Element {
    let texts = AdminTexts::of_reader();
    let tablet_texts = ScreenTexts::of(tablet_language);
    let session: Signal<Session> = use_context();
    let edited_id = edited.as_ref().map(|event| event.id);
    let author = edited
        .as_ref()
        .map_or(member.name, |event| event.author.clone());
    let mut fields = use_signal(|| match &edited {
        Some(event) => EventFields::from_draft(&event.draft),
        None => EventFields::new(local_time::now()),
    });
    let mut problem: Signal<Option<String>> = use_signal(|| None);
    let mut is_busy = use_signal(|| false);

    let save = move |event: FormEvent| async move {
        event.prevent_default();
        let draft = match fields.peek().draft(&texts.events, local_time::now()) {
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

    let now = local_time::now();
    let characters = fields.read().text.trim().chars().count();
    let period = fields.read().period(&texts.events, now);
    let is_never_shown = period.is_err();
    let sentence = period.map_or_else(
        |text| text,
        |display| event_fields::display_sentence(&texts.events, now, display),
    );
    let headings = fields
        .read()
        .headings_sentence(tablet_texts, &texts.events, now);
    let stay = fields.read().stay();
    let contacts: Vec<Contact> = contacts.into_iter().map(Contact::from).collect();

    rsx! {
        document::Stylesheet { href: SCREEN_STYLE }
        form { class: "card", onsubmit: save,
            h2 { if edited_id.is_some() { {texts.events.edit} } else { {texts.events.new} } }
            div { class: "poster",
                MessagePanel {
                    language: tablet_language,
                    heading: fields.read().heading(tablet_texts, &texts.events, now),
                    author,
                    contacts,
                    div { class: "writing",
                        // It has the text's size, which a text area does not take by itself.
                        div { class: "text-size", "aria-hidden": "true", "{fields.read().text} " }
                        textarea {
                            "aria-label": texts.events.text,
                            "aria-describedby": "characters",
                            placeholder: texts.events.placeholder,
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
                {(texts.events.characters)(characters, EventText::MAX_CHARACTERS)}
            }
            div { class: "rows",
                label { r#for: "day", {texts.events.day} }
                input {
                    id: "day",
                    r#type: "date",
                    value: "{fields.read().day()}",
                    oninput: move |event| {
                        fields.write().set_day(event.value(), local_time::now());
                    },
                }
                label { r#for: "appears", {texts.events.appears} }
                input {
                    id: "appears",
                    r#type: "datetime-local",
                    value: "{fields.read().appears_at()}",
                    oninput: move |event| fields.write().set_appears_at(event.value()),
                }
                label { r#for: "stay", {texts.events.disappears} }
                select {
                    id: "stay",
                    oninput: move |event| {
                        let value = event.value();
                        let chosen = Stay::ALL.into_iter().find(|stay| format!("{stay:?}") == value);
                        fields.write().set_stay(chosen);
                    },
                    for choice in Stay::ALL {
                        option {
                            value: "{choice:?}",
                            selected: stay == Some(choice),
                            {(texts.events.stay)(choice)}
                        }
                    }
                    option { value: "", selected: stay.is_none(), {texts.events.exact_date} }
                }
                if stay.is_none() {
                    label { r#for: "disappears", {texts.events.exact_date_label} }
                    input {
                        id: "disappears",
                        r#type: "datetime-local",
                        "aria-invalid": is_never_shown,
                        value: "{fields.read().disappears_at()}",
                        oninput: move |event| fields.write().set_disappears_at(event.value()),
                    }
                }
            }
            p {
                class: if is_never_shown { "problem" } else { "sentence" },
                role: "status",
                "{sentence}"
            }
            if let Some(headings) = headings {
                p { class: "hint", "{headings}" }
            }
            if let Some(problem) = problem() {
                p { class: "problem", role: "alert", "{problem}" }
            }
            div { class: "actions",
                button { class: "primary", r#type: "submit", disabled: is_busy() || is_never_shown, {texts.common.save} }
                if edited_id.is_some() {
                    button { r#type: "button", onclick: move |_| on_done.call(()), {texts.common.cancel} }
                }
            }
        }
    }
}
