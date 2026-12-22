use chrono::NaiveDateTime;
use dioxus::prelude::*;
use family_tablet_model::{CallCamera, CallPhase};

use crate::call::Call;
use crate::contact::Face;

#[component]
pub fn CallScreen(call: Call, now: NaiveDateTime, on_end: EventHandler<()>) -> Element {
    let name = call.contact().name();
    let is_seen = call.phase() == CallPhase::Talking && call.camera() == CallCamera::On;
    let (title, detail, button) = match call.phase() {
        CallPhase::Ringing => (
            format!("J’appelle {name}…"),
            format!("{name} va bientôt répondre."),
            "Annuler",
        ),
        CallPhase::Talking => (
            format!("Tu parles avec {name}"),
            duration(call.whole_minutes(now)),
            "Raccrocher",
        ),
        CallPhase::Unanswered => (
            format!("{name} ne répond pas"),
            "Tu peux réessayer un peu plus tard.".to_owned(),
            "Retour",
        ),
        CallPhase::Failed => (
            "L’appel ne marche pas".to_owned(),
            "Tu peux réessayer un peu plus tard.".to_owned(),
            "Retour",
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
            button { class: "end", onclick: move |_| on_end.call(()), "{button}" }
        }
    }
}

fn duration(minutes: i64) -> String {
    match minutes {
        0 => "Appel en cours".to_owned(),
        1 => "Appel en cours, 1 minute".to_owned(),
        _ => format!("Appel en cours, {minutes} minutes"),
    }
}
