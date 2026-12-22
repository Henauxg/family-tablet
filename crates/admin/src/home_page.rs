use dioxus::prelude::*;
use family_tablet_model::Event;

use crate::event_fields::Phase;
use crate::event_list::EventList;
use crate::icon::{Icon, Shape};
use crate::live_screens::LiveScreens;
use crate::page::Page;
use crate::saved_events::use_saved_events;

/// What the tablet shows now, and what it shows next.
#[component]
pub fn HomePage(on_open: EventHandler<Page>, on_edit: EventHandler<Event>) -> Element {
    let saved = use_saved_events();
    rsx! {
        div { class: "columns wide-first",
            div {
                LiveScreens { on_connect: move |()| on_open.call(Page::Settings) }
                div { class: "shortcuts",
                    button { class: "primary", onclick: move |_| on_open.call(Page::Events),
                        Icon { shape: Shape::Bubble }
                        "Écrire un message"
                    }
                    button { onclick: move |_| on_open.call(Page::Photos),
                        Icon { shape: Shape::Picture }
                        "Ajouter des photos"
                    }
                }
            }
            EventList { saved, phases: vec![Phase::Now, Phase::Later], on_edit }
        }
    }
}
