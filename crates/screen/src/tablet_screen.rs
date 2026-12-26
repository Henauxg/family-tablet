use dioxus::prelude::*;
use jiff::civil::DateTime;

use crate::call::Call;
use crate::call_screen::CallScreen;
use crate::contact::Contact;
use crate::day_part::DayPart;
use crate::home_screen::HomeScreen;
use crate::night_screen::NightScreen;
use crate::schedule::Schedule;

pub const STYLE: Asset = asset!("/assets/screen.css");

/// The whole screen. It fills its container and scales to its size.
#[component]
pub fn TabletScreen(
    now: DateTime,
    schedule: Schedule,
    call: Option<Call>,
    on_call: EventHandler<Contact>,
    on_end: EventHandler<()>,
) -> Element {
    let language = schedule.language;
    rsx! {
        document::Stylesheet { href: STYLE }
        div { class: "tablet", lang: language.code(),
            if let Some(call) = call {
                CallScreen {
                    language,
                    call,
                    tablet_hang_up: schedule.tablet_hang_up,
                    now,
                    on_end,
                }
            } else if DayPart::at(now.time()) == DayPart::Night {
                NightScreen { now, schedule, on_call }
            } else {
                HomeScreen { now, schedule, on_call }
            }
        }
    }
}
