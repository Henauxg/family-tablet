use dioxus::prelude::*;
use family_tablet_model::{InvitedContact, Welcome, paths};

use crate::api;
use crate::device::Device;
use crate::invitation_page::{self, GuideBrand};
use crate::open_app_button::OpenAppButton;
use crate::steps::Steps;

/// What comes after the password: the app on an Android phone, or what to expect without it.
#[component]
pub fn WelcomePage(welcome: Welcome) -> Element {
    let device = Device::current();
    let has_app =
        use_resource(
            move || async move { device == Device::Android && api::phone_app().await.is_ok() },
        );
    let note = (welcome.contact == InvitedContact::NoPlaceLeft).then(|| {
        rsx! {
            p { class: "card",
                "Il n’y a plus de place pour vous parmi les contacts de la tablette. Dites-le à la personne qui vous a envoyé le lien."
            }
        }
    });
    match has_app() {
        None => rsx! { p { role: "status", "Chargement…" } },
        Some(true) => rsx! { InstallApp { {note} } },
        Some(false) => rsx! { Ready { name: welcome.member.name, device, {note} } },
    }
}

#[component]
fn InstallApp(children: Element) -> Element {
    rsx! {
        Steps { current: 2, count: 3 }
        h1 { "Installez l’application" }
        p { "Votre téléphone sonnera quand la tablette vous appelle, même verrouillé." }
        {children}
        ol { class: "card how",
            li {
                a { class: "link-button primary", href: paths::PHONE_APP_INSTALLER, download: true, "Télécharger" }
                p { class: "hint", "Ce fichier est pour vous seulement\u{a0}: ne le partagez pas." }
            }
            li {
                p { "Ouvrez le fichier. Android vous met en garde\u{a0}: c’est normal, l’application ne vient pas du Play Store." }
                div { class: "drawn",
                    b { "Installer des applis inconnues" }
                    p { "Autoriser cette source " span { class: "switched-on", "activé" } }
                }
                div { class: "drawn",
                    b { "Voulez-vous installer cette application\u{a0}?" }
                    p { class: "answer", span { "Installer" } }
                }
            }
            li {
                p { "Touchez « Ouvrir » à la fin de l’installation\u{a0}: l’application vous connecte." }
                div { class: "drawn",
                    b { "Application installée." }
                    p { class: "answer", span { "Ouvrir" } }
                }
            }
        }
        p { class: "hint", "L’application est déjà installée, ou ne vous connecte pas\u{a0}?" }
        OpenAppButton {}
        button { class: "plain", onclick: move |_| invitation_page::open_back_end(),
            "Continuer sans l’application"
        }
    }
}

#[component]
fn Ready(name: String, device: Device, children: Element) -> Element {
    // The person keeps this address: it must open the back-end.
    use_hook(|| invitation_page::set_address(invitation_page::BACK_END));
    rsx! {
        GuideBrand {}
        Steps { current: 2, count: 2 }
        h1 { "C’est prêt, {name}" }
        {children}
        div { class: "card",
            p { b { "Gardez cette page à portée de main." } }
            if device == Device::Iphone {
                p { "Touchez " b { "Partager" } ", puis " b { "Sur l’écran d’accueil" } "." }
            } else {
                p { "Ajoutez-la aux favoris de votre navigateur." }
            }
        }
        div { class: "card",
            p {
                b {
                    if device == Device::Iphone {
                        "Sur iPhone, les appels sonnent seulement quand cette page est ouverte."
                    } else {
                        "Les appels sonnent seulement quand cette page est ouverte."
                    }
                }
            }
            p { class: "hint", "Les messages et les photos marchent tout le temps." }
        }
        button { class: "primary", onclick: move |_| invitation_page::open_back_end(), "Aller à l’accueil" }
    }
}
