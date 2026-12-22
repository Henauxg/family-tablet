use dioxus::prelude::*;
use family_tablet_model::{ContactCard, Event, EventId, Member};

use crate::api;
use crate::app::{Session, note_error};
use crate::event_form::EventForm;
use crate::event_list::EventList;

#[component]
pub fn EventsPage(member: Member) -> Element {
    let session: Signal<Session> = use_context();
    let mut events: Signal<Option<Vec<Event>>> = use_signal(|| None);
    let mut edited: Signal<Option<Event>> = use_signal(|| None);
    // A new number gives a new form, with its fields as at the start.
    let mut form_number = use_signal(|| 0_u32);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);

    let load = move || async move {
        match api::events().await {
            Ok(list) => {
                events.set(Some(list));
                problem.set(None);
            }
            Err(error) => problem.set(Some(note_error(session, error))),
        }
    };
    use_future(load);
    // The form shows the author's face. Without them, it only lacks that.
    let contacts = use_resource(|| async { api::contacts().await.unwrap_or_default() });
    let contacts: Vec<ContactCard> = contacts()
        .unwrap_or_default()
        .into_iter()
        .map(ContactCard::from)
        .collect();

    let mut open_form = move |event: Option<Event>| {
        edited.set(event);
        form_number += 1;
    };
    let on_remove = move |id: EventId| async move {
        match api::remove_event(id).await {
            Ok(()) => {
                if edited.peek().as_ref().is_some_and(|event| event.id == id) {
                    open_form(None);
                }
                load().await;
            }
            Err(error) => problem.set(Some(note_error(session, error))),
        }
    };
    rsx! {
        for number in [form_number()] {
            EventForm {
                key: "{number}",
                edited: edited(),
                member: member.clone(),
                contacts: contacts.clone(),
                on_done: move |()| async move {
                    open_form(None);
                    load().await;
                },
            }
        }
        if let Some(problem) = problem() {
            p { class: "problem", role: "alert", "{problem}" }
        }
        if let Some(events) = events() {
            EventList { events, on_edit: move |event| open_form(Some(event)), on_remove }
        }
    }
}
