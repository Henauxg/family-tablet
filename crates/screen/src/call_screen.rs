use dioxus::prelude::*;
use family_tablet_model::{CallCamera, CallPhase, TabletHangUp};
use jiff::civil::DateTime;

use crate::call::Call;
use crate::contact::Face;

#[component]
pub fn CallScreen(
    call: Call,
    tablet_hang_up: TabletHangUp,
    now: DateTime,
    on_end: EventHandler<()>,
) -> Element {
    let name = call.contact().name();
    let is_seen = call.phase() == CallPhase::Talking && call.camera() == CallCamera::On;
    let (title, detail) = match call.phase() {
        CallPhase::Ringing => (
            format!("J’appelle {name}…"),
            format!("{name} va bientôt répondre."),
        ),
        CallPhase::Answered => (format!("{name} a répondu"), "Un instant…".to_owned()),
        CallPhase::Talking => (
            format!("Tu parles avec {name}"),
            duration(call.whole_minutes(now)),
        ),
        CallPhase::Unanswered => (
            format!("{name} ne répond pas"),
            "Tu peux réessayer un peu plus tard.".to_owned(),
        ),
        CallPhase::Failed => (
            "L’appel ne marche pas".to_owned(),
            "Tu peux réessayer un peu plus tard.".to_owned(),
        ),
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
                    "{name} te voit"
                }
            }
            if let Some(button) = button(call.phase(), tablet_hang_up) {
                button { class: "end", onclick: move |_| on_end.call(()), "{button}" }
            }
        }
    }
}

/// The words of the button that leaves the call, when there is one.
fn button(phase: CallPhase, tablet_hang_up: TabletHangUp) -> Option<&'static str> {
    match phase {
        CallPhase::Ringing => Some("Annuler"),
        CallPhase::Answered | CallPhase::Talking => match tablet_hang_up {
            TabletHangUp::Allowed => Some("Raccrocher"),
            TabletHangUp::Hidden => None,
        },
        CallPhase::Unanswered | CallPhase::Failed => Some("Retour"),
    }
}

fn duration(minutes: i64) -> String {
    match minutes {
        0 => "Appel en cours".to_owned(),
        1 => "Appel en cours, 1 minute".to_owned(),
        _ => format!("Appel en cours, {minutes} minutes"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_answered_call_can_be_without_a_button() {
        for phase in [CallPhase::Answered, CallPhase::Talking] {
            assert_eq!(button(phase, TabletHangUp::Hidden), None);
            assert_eq!(button(phase, TabletHangUp::Allowed), Some("Raccrocher"));
        }
        for tablet_hang_up in [TabletHangUp::Hidden, TabletHangUp::Allowed] {
            let button = |phase| button(phase, tablet_hang_up);
            assert_eq!(button(CallPhase::Ringing), Some("Annuler"));
            assert_eq!(button(CallPhase::Unanswered), Some("Retour"));
            assert_eq!(button(CallPhase::Failed), Some("Retour"));
        }
    }
}
