use std::collections::HashSet;

use chrono::{Local, NaiveDateTime, TimeDelta};
use dioxus::prelude::*;
use family_tablet_model::TabletReport;
use family_tablet_screen::{Call, Contact, Schedule, TabletScreen, sample};
use gloo_timers::future::TimeoutFuture;

use crate::connection::Connection;
use crate::page_parameters::{self, DataSource};
use crate::pairing_form::PairingForm;
use crate::{connection, photo_cache, saved_state};

const STYLE: Asset = asset!("/assets/page.css");
const TICK_MILLISECONDS: u32 = 1_000;

#[component]
pub fn App() -> Element {
    let source = use_hook(page_parameters::data_source);
    rsx! {
        document::Stylesheet { href: STYLE }
        match source {
            DataSource::Demo => rsx! { Demo {} },
            DataSource::Family => rsx! { FamilyTablet {} },
        }
    }
}

#[component]
fn Demo() -> Element {
    let schedule = use_hook(|| sample::schedule(Local::now().date_naive()));
    rsx! { LiveScreen { schedule, on_change: |_| {} } }
}

#[component]
fn FamilyTablet() -> Element {
    let mut connection = use_signal(|| match saved_state::load() {
        Some(state) => Connection::Paired(state),
        None => Connection::Starting,
    });
    let mut on_screen: Signal<Option<TabletReport>> = use_signal(|| None);
    let mut follow = use_future(move || connection::follow(connection, on_screen));
    let cached = use_signal(HashSet::new);
    use_resource(move || {
        let photos = match connection() {
            Connection::Paired(state) => state.photos,
            Connection::Starting | Connection::Unpaired => Vec::new(),
        };
        photo_cache::fill(photos, cached)
    });

    match connection() {
        Connection::Starting => rsx! { p { class: "notice", "Connexion…" } },
        Connection::Unpaired => rsx! {
            PairingForm {
                on_paired: move |()| {
                    connection.set(Connection::Starting);
                    follow.restart();
                },
            }
        },
        Connection::Paired(state) => {
            let schedule = Schedule::from_state(state);
            rsx! {
                LiveScreen { schedule, on_change: move |report| on_screen.set(Some(report)) }
            }
        }
    }
}

/// The screen with its clock running. It tells `on_change` what it shows.
#[component]
fn LiveScreen(schedule: Schedule, on_change: EventHandler<TabletReport>) -> Element {
    let offset: TimeDelta = use_hook(|| page_parameters::clock_offset(Local::now().naive_local()));
    let mut now: Signal<NaiveDateTime> = use_signal(|| Local::now().naive_local() + offset);
    let mut call: Signal<Option<Call>> = use_signal(|| None);

    use_future(move || async move {
        loop {
            TimeoutFuture::new(TICK_MILLISECONDS).await;
            let time = Local::now().naive_local() + offset;
            now.set(time);
            let current = call.peek().clone();
            if let Some(current) = current {
                call.set(current.advance(time));
            }
        }
    });

    use_effect(use_reactive((&schedule,), move |(schedule,)| {
        on_change.call(schedule.report(now(), call().as_ref()));
    }));

    let on_call = move |contact: Contact| {
        call.set(Some(Call::new(
            contact,
            page_parameters::call_outcome(),
            now(),
        )));
    };
    rsx! {
        TabletScreen { now: now(), schedule, call: call(), on_call, on_end: move |()| call.set(None) }
    }
}
