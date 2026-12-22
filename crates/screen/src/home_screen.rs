use chrono::{NaiveDate, NaiveDateTime};
use dioxus::prelude::*;
use family_tablet_model::Event;

use crate::clock_face::ClockFace;
use crate::contact::{Contact, Face};
use crate::contact_bar::ContactBar;
use crate::day_part::DayPart;
use crate::french;
use crate::schedule::{Panel, Schedule, ScreenPhoto};

const SUN: Asset = asset!("/assets/sun.svg");
const MOON: Asset = asset!("/assets/moon.svg");

#[component]
pub fn HomeScreen(
    now: NaiveDateTime,
    schedule: Schedule,
    on_call: EventHandler<Contact>,
) -> Element {
    let part = DayPart::at(now.time());
    let sky = match part {
        DayPart::Morning | DayPart::Afternoon => SUN,
        DayPart::Evening | DayPart::Night => MOON,
    };
    let weekday = french::weekday(now.date());
    let day = french::day_and_month(now.date());

    let panel = match schedule.panel_at(now) {
        Panel::Message(message) => Some(message_panel(message, &schedule.contacts, now.date())),
        Panel::Agenda(events) => Some(agenda_panel(&events, now.date())),
        Panel::Photo(photo) => Some(photo_panel(photo)),
        Panel::Empty => None,
    };

    rsx! {
        main {
            class: "screen home {part.class()}",
            class: if panel.is_none() { "clock-only" },
            section { class: "now",
                img { class: "sky", src: sky, alt: "" }
                ClockFace { time: now.time() }
                p { class: "day-part", "{part.sentence()}" }
                p { class: "date", "{weekday} {day}" }
            }
            if let Some(panel) = &panel {
                section { class: "panel", {panel} }
            }
            ContactBar { contacts: schedule.contacts.clone(), on_call }
        }
    }
}

fn message_panel(event: &Event, contacts: &[Contact], today: NaiveDate) -> Element {
    let day = french::relative_day(event.draft.time.date(), today);
    let time = french::time(event.draft.time.time());
    let author = contacts
        .iter()
        .find(|contact| contact.name() == event.author);
    rsx! {
        div { class: "message",
            h1 { "{day} à {time}" }
            p { "{event.draft.text.as_str()}" }
            footer {
                if let Some(author) = author {
                    Face { contact: author.clone() }
                }
                "Message de {event.author}"
            }
        }
    }
}

fn agenda_panel(events: &[&Event], today: NaiveDate) -> Element {
    let days = events.chunk_by(|a, b| a.draft.time.date() == b.draft.time.date());
    rsx! {
        div { class: "agenda",
            for day in days {
                if let Some(first) = day.first() {
                    h1 { "{french::relative_day(first.draft.time.date(), today)}" }
                }
                for event in day {
                    div { class: "entry",
                        b { "{french::time(event.draft.time.time())}" }
                        span { "{event.draft.text.as_str()}" }
                    }
                }
            }
        }
    }
}

fn photo_panel(photo: &ScreenPhoto) -> Element {
    let caption = photo.photo.caption.as_str();
    rsx! {
        figure { key: "{photo.image}", class: "photo",
            img { src: "{photo.image}", alt: "" }
            if !caption.is_empty() {
                figcaption { "{caption}" }
            }
        }
    }
}
