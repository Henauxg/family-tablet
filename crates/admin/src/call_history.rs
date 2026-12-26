use dioxus::prelude::*;
use family_tablet_model::{CallEnding, PastCall, paths};
use family_tablet_screen::local_time;

use crate::feed::use_feed;
use crate::icon::{Icon, Shape};
use crate::tablet_title::tablet_title;
use crate::texts::{AdminTexts, HistoryTexts};

/// How many calls show before a click on the button.
const RECENT: usize = 4;

/// The tablets' last calls: who called whom, and how each ended.
#[component]
pub fn CallHistory() -> Element {
    let texts = &AdminTexts::of_reader().history;
    let mut calls: Signal<Vec<PastCall>> = use_signal(Vec::new);
    let mut shows_all = use_signal(|| false);
    use_feed(paths::PAST_CALLS, move |update: Option<Vec<PastCall>>| {
        // Without the server, the last known calls stay.
        if let Some(update) = update.filter(|update| *calls.peek() != *update) {
            calls.set(update);
        }
    });
    let calls = calls.read();
    if calls.is_empty() {
        return rsx! {};
    }
    let shown = if shows_all() { calls.len() } else { RECENT };
    let today = local_time::now().date();
    rsx! {
        section { class: "history",
            h2 { class: "group", {texts.title} }
            ul { class: "card",
                for call in calls.iter().take(shown) {
                    li { key: "{call.tablet.get()}-{call.rang_at.as_second()}",
                        class: if call.talk_seconds.is_none() { "missed" },
                        Icon { shape: Shape::Phone }
                        p {
                            {(texts.called)(
                                &tablet_title(call.tablet, call.tablet_name.as_ref()),
                                call.contact.as_str(),
                            )}
                        }
                        p { class: "hint",
                            span {
                                b { class: "outcome", {outcome(texts, call)} }
                                if let Some(end) = end(texts, call) {
                                    ", {end}"
                                }
                            }
                            " "
                            span { {(texts.time)(local_time::at(call.rang_at), today)} }
                        }
                    }
                }
                if calls.len() > RECENT {
                    li {
                        button { onclick: move |_| shows_all.toggle(),
                            if shows_all() { {texts.show_less} } else { {texts.show_more} }
                        }
                    }
                }
            }
        }
    }
}

/// How long they talked, or why they did not.
fn outcome(texts: &HistoryTexts, call: &PastCall) -> String {
    if let Some(seconds) = call.talk_seconds {
        return (texts.talk_time)(seconds / 3600, seconds / 60 % 60);
    }
    let contact = call.contact.as_str();
    match call.ending {
        CallEnding::Abandoned | CallEnding::TabletHungUp => texts.cancelled.to_owned(),
        CallEnding::Declined => (texts.declined)(contact),
        CallEnding::Unanswered => (texts.unanswered)(contact),
        CallEnding::Unconnected | CallEnding::FamilyHungUp => texts.failed.to_owned(),
    }
}

/// Who ended a call that was answered.
fn end(texts: &HistoryTexts, call: &PastCall) -> Option<String> {
    match call.ending {
        CallEnding::TabletHungUp => Some(texts.hung_up_on_tablet.to_owned()),
        CallEnding::FamilyHungUp => Some((texts.hung_up_by)(call.contact.as_str())),
        CallEnding::Abandoned
        | CallEnding::Declined
        | CallEnding::Unanswered
        | CallEnding::Unconnected => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use family_tablet_model::{ContactName, Language, TabletId};
    use jiff::Timestamp;

    #[test]
    fn a_call_says_how_long_it_was_and_how_it_ended() {
        let texts = &AdminTexts::of(Language::French).history;
        let call = |talk_seconds, ending| PastCall {
            tablet: TabletId::new(1),
            tablet_name: None,
            contact: ContactName::try_new("Marie").unwrap(),
            rang_at: Timestamp::from_second(1_800_000_000).unwrap(),
            talk_seconds,
            ending,
        };
        let talked = call(Some(750), CallEnding::FamilyHungUp);
        assert_eq!(outcome(texts, &talked), "12\u{a0}min");
        assert_eq!(end(texts, &talked).unwrap(), "raccroché par Marie");
        let missed = call(None, CallEnding::Unanswered);
        assert_eq!(outcome(texts, &missed), "Marie n’a pas répondu");
        assert_eq!(end(texts, &missed), None);
        let declined = call(None, CallEnding::Declined);
        assert_eq!(outcome(texts, &declined), "Refusé par Marie");

        let talked = |seconds| outcome(texts, &call(Some(seconds), CallEnding::FamilyHungUp));
        assert_eq!(talked(59), "Moins d’une minute");
        assert_eq!(talked(3900), "1\u{a0}h\u{a0}05");
    }
}
