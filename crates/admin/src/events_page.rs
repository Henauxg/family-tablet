use dioxus::prelude::*;
use family_tablet_model::{ContactCard, Event, EventId, Member};

use crate::api;
use crate::event_fields::Phase;
use crate::event_form::EventForm;
use crate::event_list::EventList;
use crate::live_tablets::use_live_tablets;
use crate::saved_events::use_saved_events;
use crate::texts::{AdminTexts, reader_language};

/// Writes the messages. `edited` is the one to change, which another page can choose.
#[component]
pub fn EventsPage(member: Member, mut edited: Signal<Option<Event>>) -> Element {
    let saved = use_saved_events();
    // A new number gives a new form, with its fields as at the start.
    let mut form_number = use_signal(|| 0_u32);
    // The form shows the author's face. Without them, it only lacks that.
    let contacts = use_resource(|| async { api::contacts().await.unwrap_or_default() });
    let contacts: Vec<ContactCard> = contacts()
        .unwrap_or_default()
        .into_iter()
        .map(ContactCard::from)
        .collect();

    let live = use_live_tablets();
    let tablet_language = use_memo(move || live.language().unwrap_or_else(reader_language));

    let mut open_form = move |event: Option<Event>| {
        edited.set(event);
        form_number += 1;
    };
    let on_remove = move |id: EventId| {
        if edited.peek().as_ref().is_some_and(|event| event.id == id) {
            open_form(None);
        }
    };
    rsx! {
        header { class: "page-head", h1 { {AdminTexts::of_reader().pages.events} } }
        div { class: "columns",
            for number in [form_number()] {
                EventForm {
                    key: "{number}",
                    edited: edited(),
                    member: member.clone(),
                    contacts: contacts.clone(),
                    tablet_language: tablet_language(),
                    on_done: move |()| async move {
                        open_form(None);
                        saved.load().await;
                    },
                }
            }
            EventList {
                saved,
                phases: vec![Phase::Now, Phase::Later, Phase::Over],
                on_edit: move |event| open_form(Some(event)),
                on_remove,
            }
        }
    }
}
