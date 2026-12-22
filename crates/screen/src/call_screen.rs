use chrono::NaiveDateTime;
use dioxus::prelude::*;
use family_tablet_model::CallPhase;

use crate::call::Call;
use crate::contact::Face;

#[component]
pub fn CallScreen(call: Call, now: NaiveDateTime, on_end: EventHandler<()>) -> Element {
    let name = call.contact().name();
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
