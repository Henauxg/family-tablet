use dioxus::prelude::*;
use family_tablet_model::{LiveTablet, TabletReport, TabletStatus};
use family_tablet_screen::{Call, Schedule, TabletScreen, french};
use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};

use crate::icon::{Icon, Shape};
use crate::live_tablets::{LinkState, use_live_tablets};
use crate::tablet_title::tablet_title;

/// Each tablet's screen, as it is now.
#[component]
pub fn LiveScreens(
    /// Opens the page that connects a tablet.
    on_connect: EventHandler<()>,
) -> Element {
    let live = use_live_tablets();
    let is_lost = (live.link)() == LinkState::Lost;
    rsx! {
        if is_lost {
            p { class: "problem", role: "alert",
                "Le serveur ne répond pas. Nouvel essai en cours…"
            }
        }
        match (live.tablets)() {
            None if is_lost => rsx! {},
            None => rsx! { p { class: "hint", "Connexion…" } },
            Some(tablets) if tablets.is_empty() => rsx! {
                section { class: "card no-tablet",
                    Icon { shape: Shape::Tablet }
                    h1 { "Aucune tablette n’est connectée" }
                    p { class: "hint", "Une fois connectée, son écran apparaît ici, tel qu’il est." }
                    button { onclick: move |_| on_connect.call(()), "Connecter une tablette" }
                }
            },
            Some(tablets) => rsx! {
                div { class: "live",
                    for tablet in tablets {
                        LiveView { key: "{tablet.id.get()}", tablet, is_lost }
                    }
                }
            },
        }
    }
}

#[component]
fn LiveView(tablet: LiveTablet, is_lost: bool) -> Element {
    let title = tablet_title(tablet.id, tablet.name.as_ref());
    let (class, sentence, report) = match tablet.status {
        TabletStatus::NeverSeen => ("offline", "Pas encore vue".to_owned(), None),
        TabletStatus::Offline { since, last } => {
            let sentence = format!("Hors ligne depuis : {}", local_moment(since));
            ("offline", sentence, Some(last))
        }
        TabletStatus::Online(last) if is_lost => {
            ("offline", "Dernier écran connu".to_owned(), Some(last))
        }
        TabletStatus::Online(report) => ("online", "En direct".to_owned(), Some(report)),
    };
    rsx! {
        section { class: "live-tablet {class}",
            header { class: "page-head",
                h1 { "{title}" }
                p { class: "status", "{sentence}" }
            }
            if let Some(report) = report {
                div { class: "preview-screen", "inert": "true", ReportedScreen { report } }
            }
        }
    }
}

#[component]
fn ReportedScreen(report: TabletReport) -> Element {
    let schedule = Schedule::from_report(&report);
    rsx! {
        TabletScreen {
            now: report.time,
            schedule,
            call: report.call.map(Call::from),
            on_call: |_| {},
            on_end: |()| {},
        }
    }
}

fn local_moment(time: Timestamp) -> String {
    let time = TimeZone::system().to_datetime(time);
    french::moment(time, ZonedDateTime::now().date())
}
