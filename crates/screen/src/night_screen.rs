use chrono::NaiveDateTime;
use dioxus::prelude::*;
use family_tablet_model::NightCalls;

use crate::clock_face::ClockFace;
use crate::contact::Contact;
use crate::contact_bar::ContactBar;
use crate::day_part::DayPart;
use crate::schedule::Schedule;

#[component]
pub fn NightScreen(
    now: NaiveDateTime,
    schedule: Schedule,
    on_call: EventHandler<Contact>,
) -> Element {
    rsx! {
        main { class: "screen night",
            section {
                ClockFace { time: now.time() }
                p { "{DayPart::Night.sentence()}" }
            }
            if schedule.night_calls == NightCalls::Allowed {
                ContactBar { contacts: schedule.contacts, on_call }
            }
        }
    }
}
