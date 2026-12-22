use chrono::{Local, NaiveDateTime, TimeDelta};
use dioxus::prelude::*;
use family_tablet_screen::{Call, Contact, Schedule, TabletScreen, sample};
use gloo_timers::future::TimeoutFuture;

use crate::connection::Connection;
use crate::page_parameters::{self, DataSource};
use crate::pairing_form::PairingForm;
use crate::{connection, saved_state};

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
    rsx! { LiveScreen { schedule } }
}

#[component]
fn FamilyTablet() -> Element {
    let mut connection = use_signal(|| match saved_state::load() {
        Some(state) => Connection::Paired(state),
        None => Connection::Starting,
    });
    let mut follow = use_future(move || connection::follow(connection));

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
            let schedule = Schedule {
                events: state.events,
                ..sample::without_events()
            };
            rsx! { LiveScreen { schedule } }
        }
    }
}

/// The screen with its clock running.
#[component]
fn LiveScreen(schedule: Schedule) -> Element {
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
