use dioxus::prelude::*;

const CORNER: Asset = asset!("/assets/unlock_corner.svg");
const WORD: Asset = asset!("/assets/unlock_word.svg");
const SETTINGS: Asset = asset!("/assets/unlock_settings.svg");
const LOCKED: Asset = asset!("/assets/unlock_locked.svg");

/// Shows the family how to leave the tablet's app, which locks the tablet. The app has these words
/// and this corner.
#[component]
pub fn UnlockHelp() -> Element {
    rsx! {
        details { class: "setting fold unlock-help",
            summary {
                div {
                    h2 { "Déverrouiller la tablette" }
                    p { class: "hint", "Pour changer le Wi-Fi ou un autre réglage, sur la tablette elle-même." }
                }
            }
            ol {
                Step { picture: CORNER, title: "1. Touchez le coin en haut à gauche", text: "Sept fois, en moins de cinq secondes." }
                Step { picture: WORD, title: "2. Écrivez « famille »", text: "Ce n’est pas un secret : le mot évite les erreurs." }
                Step { picture: SETTINGS, title: "3. Ouvrez les réglages d’Android", text: "Le Wi-Fi est dans « Connexions » ou « Réseau »." }
                Step { picture: LOCKED, title: "4. Revenez à l’écran d’accueil", text: "La tablette se verrouille à nouveau toute seule." }
            }
            p { class: "note",
                b { "La tablette ne répond pas ?" }
                " Tenez le bouton d’alimentation environ dix secondes : elle redémarre, et sa page revient toute seule."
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
