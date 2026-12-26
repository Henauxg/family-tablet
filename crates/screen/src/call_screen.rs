use dioxus::prelude::*;
use family_tablet_model::{CallCamera, CallPhase, Language, TabletHangUp};
use jiff::civil::DateTime;

use crate::call::Call;
use crate::contact::Face;
use crate::texts::{CallTexts, ScreenTexts};

#[component]
pub fn CallScreen(
    language: Language,
    call: Call,
    tablet_hang_up: TabletHangUp,
    now: DateTime,
    on_end: EventHandler<()>,
) -> Element {
    let texts = &ScreenTexts::of(language).call;
    let name = call.contact().name();
    let is_seen = call.phase() == CallPhase::Talking && call.camera() == CallCamera::On;
    let (title, detail) = match call.phase() {
        CallPhase::Ringing => ((texts.ringing)(name), (texts.ringing_detail)(name)),
        CallPhase::Answered => ((texts.answered)(name), texts.answered_detail.to_owned()),
        CallPhase::Talking => (
            (texts.talking)(name),
            (texts.talk_time)(call.whole_minutes(now)),
        ),
        CallPhase::Unanswered => ((texts.unanswered)(name), texts.try_later.to_owned()),
        CallPhase::Failed => (texts.failed.to_owned(), texts.try_later.to_owned()),
    };

    rsx! {
        main { class: "screen call",
            Face { contact: call.contact().clone() }
            h1 { "{title}" }
            p { "{detail}" }
            if is_seen {
                p { class: "seen",
                    svg { view_box: "0 0 24 24", "aria-hidden": "true",
                        path { d: "M3 6h11a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2zm15 4 5-3v10l-5-3z" }
                    }
                    {(texts.sees_you)(name)}
                }
            }
            if let Some(button) = button(texts, call.phase(), tablet_hang_up) {
                button { class: "end", onclick: move |_| on_end.call(()), "{button}" }
            }
        }
    }
}

/// The words of the button that leaves the call, when there is one.
fn button(
    texts: &CallTexts,
    phase: CallPhase,
    tablet_hang_up: TabletHangUp,
) -> Option<&'static str> {
    match phase {
        CallPhase::Ringing => Some(texts.cancel),
        CallPhase::Answered | CallPhase::Talking => match tablet_hang_up {
            TabletHangUp::Allowed => Some(texts.hang_up),
            TabletHangUp::Hidden => None,
        },
        CallPhase::Unanswered | CallPhase::Failed => Some(texts.back),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_answered_call_can_be_without_a_button() {
        let texts = &ScreenTexts::of(Language::French).call;
        for phase in [CallPhase::Answered, CallPhase::Talking] {
            assert_eq!(button(texts, phase, TabletHangUp::Hidden), None);
            assert_eq!(
                button(texts, phase, TabletHangUp::Allowed),
                Some("Raccrocher")
            );
        }
        for tablet_hang_up in [TabletHangUp::Hidden, TabletHangUp::Allowed] {
            let button = |phase| button(texts, phase, tablet_hang_up);
            assert_eq!(button(CallPhase::Ringing), Some("Annuler"));
            assert_eq!(button(CallPhase::Unanswered), Some("Retour"));
            assert_eq!(button(CallPhase::Failed), Some("Retour"));
        }
    }
}
