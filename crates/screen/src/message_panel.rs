use dioxus::prelude::*;
use family_tablet_model::Language;

use crate::contact::{Contact, Face};
use crate::texts::ScreenTexts;

/// A message as the tablet shows it. `children` is its text, which the back-end writes in place.
#[component]
pub fn MessagePanel(
    language: Language,
    heading: String,
    author: String,
    contacts: Vec<Contact>,
    children: Element,
) -> Element {
    let texts = ScreenTexts::of(language);
    let face = contacts
        .into_iter()
        .find(|contact| contact.name() == author);
    rsx! {
        div { class: "message", lang: language.code(),
            h1 { "{heading}" }
            {children}
            footer {
                if let Some(face) = face {
                    Face { contact: face }
                }
                {(texts.message_from)(&author)}
            }
        }
    }
}
