use dioxus::prelude::*;

use crate::contact::{Contact, Face};

/// A message as the tablet shows it. `children` is its text, which the back-end writes in place.
#[component]
pub fn MessagePanel(
    heading: String,
    author: String,
    contacts: Vec<Contact>,
    children: Element,
) -> Element {
    let face = contacts
        .into_iter()
        .find(|contact| contact.name() == author);
    rsx! {
        div { class: "message",
            h1 { "{heading}" }
            {children}
            footer {
                if let Some(face) = face {
                    Face { contact: face }
                }
                "Message de {author}"
            }
        }
    }
}
