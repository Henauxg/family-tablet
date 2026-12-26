use dioxus::prelude::*;
use family_tablet_model::Event;

use crate::call_history::CallHistory;
use crate::event_fields::Phase;
use crate::event_list::EventList;
use crate::icon::{Icon, Shape};
use crate::live_screens::LiveScreens;
use crate::page::Page;
use crate::saved_events::use_saved_events;
use crate::texts::AdminTexts;

/// What the tablet shows now, what it shows next, and its last calls.
#[component]
pub fn HomePage(on_open: EventHandler<Page>, on_edit: EventHandler<Event>) -> Element {
    let texts = AdminTexts::of_reader();
    let saved = use_saved_events();
    rsx! {
        div { class: "columns wide-first",
            div {
                LiveScreens { on_connect: move |()| on_open.call(Page::Settings) }
                div { class: "shortcuts",
                    button { class: "primary", onclick: move |_| on_open.call(Page::Events),
                        Icon { shape: Shape::Bubble }
                        {texts.home.write_message}
                    }
                    button { onclick: move |_| on_open.call(Page::Photos),
                        Icon { shape: Shape::Picture }
                        {texts.photos.add}
                    }
                }
            }
            div {
                EventList { saved, phases: vec![Phase::Now, Phase::Later], on_edit }
                CallHistory {}
            }
        }
    }
}
