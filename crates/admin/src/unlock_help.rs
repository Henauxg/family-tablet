use dioxus::prelude::*;

use crate::texts::AdminTexts;

const CORNER: Asset = asset!("/assets/unlock_corner.svg");
const WORD: Asset = asset!("/assets/unlock_word.svg");
const SETTINGS: Asset = asset!("/assets/unlock_settings.svg");
const LOCKED: Asset = asset!("/assets/unlock_locked.svg");

/// Shows the family how to leave the tablet's app, which locks the tablet. The app has these words
/// and this corner.
#[component]
pub fn UnlockHelp() -> Element {
    let texts = &AdminTexts::of_reader().unlock;
    rsx! {
        details { class: "setting fold unlock-help",
            summary {
                div {
                    h2 { {texts.title} }
                    p { class: "hint", {texts.hint} }
                }
            }
            ol {
                Step { picture: CORNER, title: texts.corner, text: texts.corner_text }
                Step { picture: WORD, title: texts.word, text: texts.word_text }
                Step { picture: SETTINGS, title: texts.settings, text: texts.settings_text }
                Step { picture: LOCKED, title: texts.home, text: texts.home_text }
            }
            p { class: "note",
                b { {texts.no_answer} }
                " {texts.no_answer_text}"
            }
        }
    }
}

/// The text says what the picture shows, so screen readers skip the picture.
#[component]
fn Step(picture: Asset, title: &'static str, text: &'static str) -> Element {
    rsx! {
        li {
            img { src: picture, alt: "" }
            div {
                b { "{title}" }
                p { "{text}" }
            }
        }
    }
}
