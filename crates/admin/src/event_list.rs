use dioxus::prelude::*;
use family_tablet_model::{Event, EventId};
use family_tablet_screen::french;
use jiff::ZonedDateTime;

use crate::event_fields::Phase;
use crate::icon::{Icon, Shape};
use crate::saved_events::SavedEvents;

/// The messages in one of `phases`, under a title for each phase.
#[component]
pub fn EventList(
    saved: SavedEvents,
    phases: Vec<Phase>,
    on_edit: EventHandler<Event>,
    /// Told once the server removed it.
    on_remove: Option<EventHandler<EventId>>,
) -> Element {
    let now = ZonedDateTime::now().datetime();
    let events = (saved.events)();
    let sections: Vec<(Phase, Vec<Event>)> = phases
        .into_iter()
        .map(|phase| {
            let in_phase = |event: &&Event| Phase::at(now, event.draft.display) == phase;
            let events = events.iter().flatten().filter(in_phase).cloned().collect();
            (phase, events)
        })
        .filter(|(_, events): &(Phase, Vec<Event>)| !events.is_empty())
        .collect();
    let remove = move |id: EventId| async move {
        if saved.remove(id).await
            && let Some(on_remove) = on_remove
        {
            on_remove.call(id);
        }
    };
    rsx! {
        div { class: "events",
            if let Some(problem) = (saved.problem)() {
                p { class: "problem", role: "alert", "{problem}" }
            }
            if events.is_some() && sections.is_empty() {
                p { class: "nothing", "Aucun message prévu." }
            }
            for (phase, events) in sections {
                section { key: "{phase.title()}",
                    h2 { class: "group", "{phase.title()}" }
                    for event in events {
                        EventRow { key: "{event.id.get()}", event, phase, on_edit, on_remove: remove }
                    }
                }
            }
        }
    }
}

#[component]
fn EventRow(
    event: Event,
    phase: Phase,
    on_edit: EventHandler<Event>,
    on_remove: EventHandler<EventId>,
) -> Element {
    let mut is_confirming = use_signal(|| false);
    let today = ZonedDateTime::now().date();
    let draft = &event.draft;
    let (appears_at, disappears_at) = (draft.display.appears_at(), draft.display.disappears_at());
    let period = if phase == Phase::Now {
        format!("À l’écran jusqu’à {}", french::moment(disappears_at, today))
    } else {
        let start = french::moment(appears_at, today);
        let end = french::moment(disappears_at, appears_at.date());
        format!("Affiché : {start}, jusqu’à {end}")
    };
    let id = event.id;
    let edited = event.clone();
    rsx! {
        article { class: "card event-row", class: if phase == Phase::Now { "on-air" },
            p { class: "day-tile", title: french::day_and_month(draft.day),
                "{french::short_weekday(draft.day)}"
                b { "{draft.day.day()}" }
            }
            div {
                p { class: "event-text", "{french::unbroken(draft.text.as_str())}" }
                p { class: "hint", "{period}. Écrit par {event.author}." }
            }
            if is_confirming() {
                div { class: "actions",
                    button { class: "danger", onclick: move |_| on_remove.call(id), "Supprimer" }
                    button { onclick: move |_| is_confirming.set(false), "Garder" }
                }
            } else {
                div { class: "tools",
                    button {
                        class: "icon-button",
                        "aria-label": "Modifier le message",
                        title: "Modifier",
                        onclick: move |_| on_edit.call(edited.clone()),
                        Icon { shape: Shape::Pencil }
                    }
                    button {
                        class: "icon-button",
                        "aria-label": "Supprimer le message",
                        title: "Supprimer",
                        onclick: move |_| is_confirming.set(true),
                        Icon { shape: Shape::Bin }
                    }
                }
            }
        }
    }
}
