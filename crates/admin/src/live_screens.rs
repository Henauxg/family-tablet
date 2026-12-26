use dioxus::prelude::*;
use family_tablet_model::{Language, LiveTablet, TabletReport, TabletStatus};
use family_tablet_screen::{Call, Schedule, TabletScreen, local_time};

use crate::icon::{Icon, Shape};
use crate::live_tablets::{LinkState, use_live_tablets};
use crate::tablet_title::tablet_title;
use crate::texts::AdminTexts;

/// Each tablet's screen, as it is now.
#[component]
pub fn LiveScreens(
    /// Opens the page that connects a tablet.
    on_connect: EventHandler<()>,
) -> Element {
    let texts = AdminTexts::of_reader();
    let live = use_live_tablets();
    let is_lost = (live.link)() == LinkState::Lost;
    rsx! {
        if is_lost {
            p { class: "problem", role: "alert",
                {texts.home.server_lost}
            }
        }
        match (live.tablets)() {
            None if is_lost => rsx! {},
            None => rsx! { p { class: "hint", {texts.common.connecting} } },
            Some(tablets) if tablets.is_empty() => rsx! {
                section { class: "card no-tablet",
                    Icon { shape: Shape::Tablet }
                    h1 { {texts.home.no_tablet} }
                    p { class: "hint", {texts.home.no_tablet_hint} }
                    button { onclick: move |_| on_connect.call(()), {texts.tablets.connect} }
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
    let texts = &AdminTexts::of_reader().home;
    let title = tablet_title(tablet.id, tablet.name.as_ref());
    let (class, sentence, report) = match tablet.status {
        TabletStatus::NeverSeen => ("offline", texts.never_seen.to_owned(), None),
        TabletStatus::Offline { since, last } => {
            let sentence = (texts.offline_since)(local_time::at(since), local_time::now().date());
            ("offline", sentence, Some(last))
        }
        TabletStatus::Online(last) if is_lost => {
            ("offline", texts.last_known_screen.to_owned(), Some(last))
        }
        TabletStatus::Online(report) => ("online", texts.live.to_owned(), Some(report)),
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
    let schedule = Schedule::from_report(&report, Language::French);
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
