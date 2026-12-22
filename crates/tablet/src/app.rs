use std::collections::HashSet;

use chrono::{Local, NaiveDateTime, TimeDelta};
use dioxus::core::Task;
use dioxus::prelude::*;
use family_tablet_call::Ending;
use family_tablet_model::{CallCamera, CallPhase, TabletReport};
use family_tablet_screen::{Call, Contact, Schedule, TabletScreen, sample};
use gloo_timers::future::TimeoutFuture;

use crate::connection::Connection;
use crate::line::Line;
use crate::page_parameters::{self, DataSource};
use crate::pairing_form::PairingForm;
use crate::{connection, photo_cache, saved_state};

const STYLE: Asset = asset!("/assets/page.css");
/// Twilio's SDK, which `phone` uses. It is already minified.
const TWILIO: Asset = asset!(
    "/assets/twilio/twilio.min.js",
    AssetOptions::js().with_minify(false)
);
const TICK_MILLISECONDS: u32 = 1_000;
/// How long the screen says why a call ended.
const ENDING_MILLISECONDS: u32 = 10_000;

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
    rsx! { LiveScreen {
        schedule,
        line: Line::Simulated(page_parameters::answer()),
        on_change: |_| {},
    } }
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
                document::Script { src: TWILIO }
                LiveScreen {
                    schedule,
                    line: Line::Family,
                    on_change: move |report| on_screen.set(Some(report)),
                }
            }
        }
    }
}

/// The screen with its clock running. It tells `on_change` what it shows.
#[component]
fn LiveScreen(schedule: Schedule, line: Line, on_change: EventHandler<TabletReport>) -> Element {
    let offset: TimeDelta = use_hook(|| page_parameters::clock_offset(Local::now().naive_local()));
    let mut now: Signal<NaiveDateTime> = use_signal(|| Local::now().naive_local() + offset);
    let mut call: Signal<Option<Call>> = use_signal(|| None);
    let mut call_task: Signal<Option<Task>> = use_signal(|| None);

    use_future(move || async move {
        loop {
            TimeoutFuture::new(TICK_MILLISECONDS).await;
            now.set(Local::now().naive_local() + offset);
        }
    });

    use_effect(use_reactive((&schedule,), move |(schedule,)| {
        on_change.call(schedule.report(now(), call().as_ref()));
    }));

    let mut change = move |change: &dyn Fn(&mut Call, NaiveDateTime)| {
        if let Some(call) = call.write().as_mut() {
            change(call, Local::now().naive_local() + offset);
        }
    };
    let on_call = move |contact: Contact| {
        // A hand that trembles touches the button twice.
        if call.peek().is_some() {
            return;
        }
        let id = contact.card.id;
        call.set(Some(Call::new(contact, now())));
        let task = spawn(async move {
            let on_answer = |camera: CallCamera| change(&|call, now| call.answered(camera, now));
            let explanation = match line.call(id, on_answer).await {
                Ending::HungUp => None,
                Ending::Unanswered => Some(CallPhase::Unanswered),
                Ending::Failed | Ending::UsePhone => Some(CallPhase::Failed),
            };
            if let Some(phase) = explanation {
                change(&|call, now| call.enter(phase, now));
                TimeoutFuture::new(ENDING_MILLISECONDS).await;
            }
            call.set(None);
        });
        call_task.set(Some(task));
    };
    let on_end = move |()| {
        if let Some(task) = call_task.take() {
            task.cancel();
        }
        call.set(None);
    };
    rsx! {
        TabletScreen { now: now(), schedule, call: call(), on_call, on_end }
    }
}
