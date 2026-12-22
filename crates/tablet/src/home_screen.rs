use chrono::{NaiveDate, NaiveDateTime};
use dioxus::prelude::*;

use crate::clock_face::ClockFace;
use crate::contact::Contact;
use crate::contact_bar::ContactBar;
use crate::day_part::DayPart;
use crate::french;
use crate::schedule::{AgendaEntry, Message, Panel, Photo, Schedule};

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

    rsx! {
        main { class: "screen home {part.class()}",
            section { class: "now",
                img { class: "sky", src: sky, alt: "" }
                ClockFace { time: now.time() }
                p { class: "day-part", "{part.sentence()}" }
                p { class: "date", "{weekday} {day}" }
            }
            section { class: "panel",
                match schedule.panel_at(now) {
                    Panel::Message(message) => message_panel(message, now.date()),
                    Panel::Agenda(entries) => agenda_panel(entries, now.date()),
                    Panel::Photo(photo) => photo_panel(photo),
                    Panel::Empty => rsx! {},
                }
            }
            ContactBar { contacts: schedule.contacts.clone(), on_call }
        }
    }
}

fn message_panel(message: &Message, today: NaiveDate) -> Element {
    let day = french::relative_day(message.event_time.date(), today);
    let time = french::time(message.event_time.time());
    let author = &message.author;
    rsx! {
        div { class: "message",
            h1 { "{day} à {time}" }
            p { "{message.text}" }
            footer {
                img { class: "face", src: author.face, alt: "" }
                "Message de {author.name}"
            }
        }
    }
}

fn agenda_panel(entries: &[AgendaEntry], today: NaiveDate) -> Element {
    let days = entries.chunk_by(|a, b| a.date == b.date);
    rsx! {
        div { class: "agenda",
            for day in days {
                if let Some(first) = day.first() {
                    h1 { "{french::relative_day(first.date, today)}" }
                }
                for entry in day {
                    div { class: "entry",
                        b { "{french::time(entry.time)}" }
                        span { "{entry.text}" }
                    }
                }
            }
        }
    }
}

fn photo_panel(photo: &Photo) -> Element {
    rsx! {
        figure { key: "{photo.caption}", class: "photo",
            img { src: photo.image, alt: "" }
            figcaption { "{photo.caption}" }
        }
    }
}
