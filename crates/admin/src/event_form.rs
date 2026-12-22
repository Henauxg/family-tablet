use chrono::Local;
use dioxus::prelude::*;
use family_tablet_model::{ContactCard, Event, EventId, EventText, Member, TabletState};
use family_tablet_screen::{Schedule, TabletScreen};

use crate::api;
use crate::app::{Session, note_error};
use crate::event_fields::{self, EventFields};

/// Adds an event, or changes `edited`, with a preview of the tablet.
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
        let draft = match fields.peek().draft() {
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

    let draft = fields.read().draft();
    let now = Local::now().naive_local();
    let characters = fields.read().text.trim().chars().count();
    let (preview_time, events) = match &draft {
        Ok(draft) => {
            let time = if draft.display.contains(now) {
                now
            } else {
                draft.display.appears_at()
            };
            let event = Event {
                id: EventId::new(0),
                author,
                draft: draft.clone(),
            };
            (time, vec![event])
        }
        Err(_) => (now, Vec::new()),
    };
    let schedule = Schedule::from_state(TabletState {
        events,
        contacts,
        ..TabletState::default()
    });

    rsx! {
        div { class: "editor",
            form { class: "card", onsubmit: save,
                h2 { if edited_id.is_some() { "Modifier le message" } else { "Nouveau message" } }
                label { r#for: "text", "Message" }
                textarea {
                    id: "text",
                    rows: "3",
                    value: "{fields.read().text}",
                    oninput: move |event| fields.write().text = event.value(),
                }
                p { class: "hint", "{characters} caractères sur {EventText::MAX_CHARACTERS}" }
                div { class: "pair",
                    div {
                        label { r#for: "date", "Jour" }
                        input {
                            id: "date",
                            r#type: "date",
                            value: "{fields.read().date()}",
                            oninput: move |event| fields.write().set_date(event.value()),
                        }
                    }
                    div {
                        label { r#for: "time", "Heure de l’événement" }
                        input {
                            id: "time",
                            r#type: "time",
                            value: "{fields.read().time()}",
                            oninput: move |event| fields.write().set_time(event.value()),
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
                        label { r#for: "disappears", "Disparaît" }
                        input {
                            id: "disappears",
                            r#type: "datetime-local",
                            value: "{fields.read().disappears_at()}",
                            oninput: move |event| fields.write().set_disappears_at(event.value()),
                        }
                    }
                }
                if let Ok(draft) = &draft {
                    p { class: "sentence", "{event_fields::display_sentence(now, draft.display)}" }
                }
                if let Some(problem) = problem() {
                    p { class: "problem", role: "alert", "{problem}" }
                }
                div { class: "actions",
                    button { class: "primary", r#type: "submit", disabled: is_busy(), "Enregistrer" }
                    if edited_id.is_some() {
                        button { r#type: "button", onclick: move |_| on_done.call(()), "Annuler" }
                    }
                }
            }
            section { class: "preview", "aria-label": "Aperçu de la tablette",
                h2 { "Aperçu" }
                div { class: "preview-screen", "inert": "true",
                    TabletScreen { now: preview_time, schedule, call: None, on_call: |_| {}, on_end: |()| {} }
                }
            }
        }
    }
}
