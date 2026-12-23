use dioxus::prelude::*;
use family_tablet_model::{CallEnding, PastCall, paths};
use family_tablet_screen::french;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};

use crate::feed::use_feed;
use crate::icon::{Icon, Shape};
use crate::tablet_title::tablet_title;

/// How many calls show before a click on the button.
const RECENT: usize = 4;

/// The tablets' last calls, and how each ended.
#[component]
pub fn CallHistory() -> Element {
    let mut calls: Signal<Vec<PastCall>> = use_signal(Vec::new);
    let mut shows_all = use_signal(|| false);
    use_feed(paths::PAST_CALLS, move |update: Option<Vec<PastCall>>| {
        // Without the server, the last known calls stay.
        if let Some(update) = update.filter(|update| *calls.peek() != *update) {
            calls.set(update);
        }
    });
    let calls = calls.read();
    let Some(first) = calls.first() else {
        return rsx! {};
    };
    let has_several_tablets = calls.iter().any(|call| call.tablet != first.tablet);
    let shown = if shows_all() { calls.len() } else { RECENT };
    let today = ZonedDateTime::now().date();
    rsx! {
        section { class: "history",
            h2 { class: "group", "Appels" }
            ul { class: "card",
                for call in calls.iter().take(shown) {
                    li { key: "{call.tablet.get()}-{call.rang_at.as_second()}",
                        class: if call.talk_seconds.is_none() { "missed" },
                        Icon { shape: Shape::Phone }
                        p { "{call.contact.as_str()}" }
                        p { class: "outcome", "{outcome(call)}" }
                        p { class: "hint",
                            if has_several_tablets {
                                "{tablet_title(call.tablet, call.tablet_name.as_ref())}. "
                            }
                            "{day_and_time(call.rang_at, today)}"
                            if let Some(end) = end(call) {
                                ", {end}"
                            }
                        }
                    }
                }
                if calls.len() > RECENT {
                    li {
                        button { onclick: move |_| shows_all.toggle(),
                            if shows_all() { "Voir moins" } else { "Voir plus" }
                        }
                    }
                }
            }
        }
    }
}

/// How long they talked, or why they did not.
fn outcome(call: &PastCall) -> String {
    if let Some(seconds) = call.talk_seconds {
        return duration(seconds);
    }
    let reason = match call.ending {
        CallEnding::Abandoned | CallEnding::TabletHungUp => "Annulé sur la tablette",
        CallEnding::Declined => "Refusé",
        CallEnding::Unanswered => "Sans réponse",
        CallEnding::Unconnected | CallEnding::FamilyHungUp => "La connexion a échoué",
    };
    reason.to_owned()
}

/// Who ended a call that was answered.
fn end(call: &PastCall) -> Option<String> {
    match call.ending {
        CallEnding::TabletHungUp => Some("raccroché sur la tablette".to_owned()),
        CallEnding::FamilyHungUp => Some(format!("raccroché par {}", call.contact.as_str())),
        CallEnding::Abandoned
        | CallEnding::Declined
        | CallEnding::Unanswered
        | CallEnding::Unconnected => None,
    }
}

fn duration(seconds: u32) -> String {
    match (seconds / 3600, seconds / 60 % 60) {
        (0, 0) => "Moins d’une minute".to_owned(),
        (0, minutes) => format!("{minutes}\u{a0}min"),
        (hours, minutes) => format!("{hours}\u{a0}h\u{a0}{minutes:02}"),
    }
}

fn day_and_time(moment: Timestamp, today: Date) -> String {
    let moment = TimeZone::system().to_datetime(moment);
    let time = french::time(moment.time());
    let day = if moment.date().tomorrow().ok() == Some(today) {
        "Hier".to_owned()
    } else {
        french::relative_day(moment.date(), today)
    };
    format!("{day} à {time}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use family_tablet_model::{ContactName, TabletId};

    #[test]
    fn a_call_says_how_long_it_was_and_how_it_ended() {
        let call = |talk_seconds, ending| PastCall {
            tablet: TabletId::new(1),
            tablet_name: None,
            contact: ContactName::try_new("Marie").unwrap(),
            rang_at: Timestamp::from_second(1_800_000_000).unwrap(),
            talk_seconds,
            ending,
        };
        let talked = call(Some(750), CallEnding::FamilyHungUp);
        assert_eq!(outcome(&talked), "12\u{a0}min");
        assert_eq!(end(&talked).unwrap(), "raccroché par Marie");
        let missed = call(None, CallEnding::Unanswered);
        assert_eq!(outcome(&missed), "Sans réponse");
        assert_eq!(end(&missed), None);

        assert_eq!(duration(59), "Moins d’une minute");
        assert_eq!(duration(3900), "1\u{a0}h\u{a0}05");
    }
}
