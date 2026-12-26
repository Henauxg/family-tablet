use dioxus::prelude::*;
use family_tablet_model::NightCalls;
use jiff::civil::DateTime;

use crate::clock_face::ClockFace;
use crate::contact::Contact;
use crate::contact_bar::ContactBar;
use crate::day_part::DayPart;
use crate::schedule::Schedule;
use crate::texts::ScreenTexts;

#[component]
pub fn NightScreen(now: DateTime, schedule: Schedule, on_call: EventHandler<Contact>) -> Element {
    let language = schedule.language;
    let texts = ScreenTexts::of(language);
    rsx! {
        main { class: "screen night",
            section {
                ClockFace { time: now.time() }
                p { {(texts.part_of_day)(DayPart::Night)} }
            }
            if schedule.night_calls == NightCalls::Allowed {
                ContactBar { language, contacts: schedule.contacts, on_call }
            }
        }
    }
}
