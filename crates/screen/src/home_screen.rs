use dioxus::prelude::*;
use family_tablet_model::{Event, Language};
use jiff::civil::{Date, DateTime};

use crate::clock_face::ClockFace;
use crate::contact::Contact;
use crate::contact_bar::ContactBar;
use crate::day_part::DayPart;
use crate::message_panel::MessagePanel;
use crate::schedule::{Panel, Schedule, ScreenPhoto};
use crate::texts::ScreenTexts;

const SUN: Asset = asset!("/assets/sun.svg");
const MOON: Asset = asset!("/assets/moon.svg");

/// How many letters the date has at most, in its usual size.
const LONG_DATE: usize = 21;

/// The browser takes a photo as ten times its size, then `screen.css` limits it to its place.
const PHOTO_DENSITY: &str = "0.1x";

#[component]
pub fn HomeScreen(now: DateTime, schedule: Schedule, on_call: EventHandler<Contact>) -> Element {
    let language = schedule.language;
    let texts = ScreenTexts::of(language);
    let date = (texts.date)(now.date());
    let part = DayPart::at(now.time());
    let sky = match part {
        DayPart::Morning | DayPart::Afternoon => SUN,
        DayPart::Evening | DayPart::Night => MOON,
    };

    let panel = match schedule.panel_at(now) {
        Panel::Message(message) => Some(message_panel(
            language,
            message,
            &schedule.contacts,
            now.date(),
        )),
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
                p { class: "day-part", {(texts.part_of_day)(part)} }
                p { class: "date", class: if date.chars().count() > LONG_DATE { "long-date" }, "{date}" }
            }
            if let Some(panel) = &panel {
                section { class: "panel", {panel} }
            }
            ContactBar { language, contacts: schedule.contacts.clone(), on_call }
        }
    }
}

fn message_panel(language: Language, event: &Event, contacts: &[Contact], today: Date) -> Element {
    let texts = ScreenTexts::of(language);
    let day = (texts.relative_day)(event.draft.day, today);
    let author = event.author.clone();
    rsx! {
        MessagePanel { language, heading: day, author, contacts: contacts.to_vec(),
            p { {(texts.unbroken)(event.draft.text.as_str())} }
        }
    }
}

fn photo_panel(photo: &ScreenPhoto) -> Element {
    let caption = photo.photo.caption.as_str();
    rsx! {
        figure { key: "{photo.image}", class: "photo",
            img { srcset: "{photo.image} {PHOTO_DENSITY}", alt: "" }
            if !caption.is_empty() {
                figcaption { "{caption}" }
            }
        }
    }
}
