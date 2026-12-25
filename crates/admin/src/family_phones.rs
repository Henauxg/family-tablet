use dioxus::prelude::*;
use family_tablet_model::FamilyPhone;
use family_tablet_screen::{french, local_time};

use crate::api;

/// The phones that ring, with the version of their app.
#[component]
pub fn FamilyPhones() -> Element {
    // The rest of the page says when the server does not answer.
    let phones = use_resource(async || api::phones().await.unwrap_or_default());
    let phones = phones().unwrap_or_default();
    if phones.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "setting",
            div {
                h2 { "Téléphones qui sonnent" }
                for phone in phones {
                    p { class: "hint", b { "{phone.owner}" } "\u{a0}: {description(&phone)}" }
                }
            }
        }
    }
}

fn description(phone: &FamilyPhone) -> String {
    let version = match phone.app_version {
        Some(version) => format!("version {version}"),
        None => "version d’avant la 0.2.2".to_owned(),
    };
    match phone.last_contact {
        Some(contact) => {
            let contact = french::moment(local_time::at(contact), local_time::now().date());
            format!("{version}, dernier contact\u{a0}: {contact}")
        }
        None => version,
    }
}
