use dioxus::prelude::*;
use family_tablet_model::{ContactCard, paths};

/// How many colors the letters have in `screen.css`.
const LETTER_COLORS: u32 = 4;

/// Someone the tablet can call, and the address of their photo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contact {
    pub card: ContactCard,
    pub image: Option<String>,
}

impl Contact {
    pub fn name(&self) -> &str {
        self.card.name.as_str()
    }
}

impl From<ContactCard> for Contact {
    fn from(card: ContactCard) -> Self {
        Self {
            image: card
                .face
                .map(|version| paths::contact_face(card.id, version)),
            card,
        }
    }
}

/// The contact's photo, or else the first letter of the name.
#[component]
pub fn Face(contact: Contact) -> Element {
    let letter: String = contact
        .name()
        .chars()
        .take(1)
        .flat_map(char::to_uppercase)
        .collect();
    let color = contact.card.id.get() % LETTER_COLORS;
    rsx! {
        if let Some(image) = contact.image {
            img { class: "face", src: "{image}", alt: "" }
        } else {
            svg { class: "face letter-{color}", view_box: "0 0 100 100",
                rect { width: "100", height: "100" }
                text { x: "50", y: "53", "{letter}" }
            }
        }
    }
}
