use dioxus::prelude::*;
use family_tablet_model::{Event, EventId};
use family_tablet_screen::local_time;

use crate::event_fields::Phase;
use crate::icon::{Icon, Shape};
use crate::saved_events::SavedEvents;
use crate::texts::AdminTexts;

/// The messages in one of `phases`, under a title for each phase.
#[component]
pub fn EventList(
    saved: SavedEvents,
    phases: Vec<Phase>,
    on_edit: EventHandler<Event>,
    /// Told once the server removed it.
    on_remove: Option<EventHandler<EventId>>,
) -> Element {
    let texts = &AdminTexts::of_reader().events;
    let now = local_time::now();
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
                p { class: "nothing", {texts.none} }
            }
            for (phase, events) in sections {
                section { key: "{phase:?}",
                    h2 { class: "group", {(texts.phase)(phase)} }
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
    let texts = AdminTexts::of_reader();
    let mut is_confirming = use_signal(|| false);
    let today = local_time::now().date();
    let draft = &event.draft;
    let (appears_at, disappears_at) = (draft.display.appears_at(), draft.display.disappears_at());
    let period = if phase == Phase::Now {
        (texts.events.on_screen_until)(disappears_at, today)
    } else {
        (texts.events.on_screen_between)(appears_at, disappears_at, today)
    };
    let id = event.id;
    let edited = event.clone();
    rsx! {
        article { class: "card event-row", class: if phase == Phase::Now { "on-air" },
            p { class: "day-tile", title: (texts.events.day_and_month)(draft.day),
                {(texts.events.short_weekday)(draft.day)}
                b { "{draft.day.day()}" }
            }
            div {
                p { class: "event-text", {(texts.events.unbroken)(draft.text.as_str())} }
                p { class: "hint", "{period} {(texts.events.written_by)(&event.author)}" }
            }
            if is_confirming() {
                div { class: "actions",
                    button { class: "danger", onclick: move |_| on_remove.call(id), {texts.common.delete} }
                    button { onclick: move |_| is_confirming.set(false), {texts.common.keep} }
                }
            } else {
                div { class: "tools",
                    button {
                        class: "icon-button",
                        "aria-label": texts.events.edit,
                        title: texts.common.edit,
                        onclick: move |_| on_edit.call(edited.clone()),
                        Icon { shape: Shape::Pencil }
                    }
                    button {
                        class: "icon-button",
                        "aria-label": texts.events.delete,
                        title: texts.common.delete,
                        onclick: move |_| is_confirming.set(true),
                        Icon { shape: Shape::Bin }
                    }
                }
            }
        }
    }
}
