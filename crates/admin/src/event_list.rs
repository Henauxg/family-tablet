use chrono::Local;
use dioxus::prelude::*;
use family_tablet_model::{Event, EventId};
use family_tablet_screen::french;

use crate::event_fields::Phase;

#[component]
pub fn EventList(
    events: Vec<Event>,
    on_edit: EventHandler<Event>,
    on_remove: EventHandler<EventId>,
) -> Element {
    let now = Local::now().naive_local();
    let sections = [
        (Phase::Now, "À l’écran maintenant"),
        (Phase::Later, "À venir"),
        (Phase::Over, "Passés"),
    ];
    rsx! {
        if events.is_empty() {
            p { class: "hint", "Aucun message pour l’instant." }
        }
        for (phase, title) in sections {
            if events.iter().any(|event| Phase::at(now, event.draft.display) == phase) {
                section { key: "{title}", class: "events",
                    h2 { "{title}" }
                    for event in events.iter().filter(|event| Phase::at(now, event.draft.display) == phase) {
                        EventRow { key: "{event.id.get()}", event: event.clone(), on_edit, on_remove }
                    }
                }
            }
        }
    }
}

#[component]
fn EventRow(
    event: Event,
    on_edit: EventHandler<Event>,
    on_remove: EventHandler<EventId>,
) -> Element {
    let mut is_confirming = use_signal(|| false);
    let today = Local::now().date_naive();
    let draft = &event.draft;
    let day = french::relative_day(draft.time.date(), today);
    let time = french::time(draft.time.time());
    let start = french::moment(draft.display.appears_at(), today);
    let end = french::moment(
        draft.display.disappears_at(),
        draft.display.appears_at().date(),
    );
    let id = event.id;
    rsx! {
        article { class: "card event",
            div {
                h3 { "{day} à {time}" }
                p { "{draft.text.as_str()}" }
                p { class: "hint", "Affiché : {start}, jusqu’à {end}. Écrit par {event.author}." }
            }
            div { class: "actions",
                if is_confirming() {
                    button { class: "danger", onclick: move |_| on_remove.call(id), "Supprimer pour de bon" }
                    button { onclick: move |_| is_confirming.set(false), "Garder" }
                } else {
                    button { onclick: move |_| on_edit.call(event.clone()), "Modifier" }
                    button { onclick: move |_| is_confirming.set(true), "Supprimer" }
                }
            }
        }
    }
}
