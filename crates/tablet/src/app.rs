use std::collections::HashSet;

use dioxus::core::Task;
use dioxus::prelude::*;
use family_tablet_call::{CallEvent, Ending};
use family_tablet_model::{CallPhase, Language, TabletReport};
use family_tablet_screen::{
    Call, Contact, Schedule, ScreenTexts, TabletScreen, local_time, sample,
};
use gloo_timers::future::TimeoutFuture;
use jiff::SignedDuration;
use jiff::civil::DateTime;

use crate::connection::Connection;
use crate::line::Line;
use crate::page_parameters::{self, DataSource};
use crate::pairing_form::PairingForm;
use crate::{connection, photo_cache, saved_state};

const STYLE: Asset = asset!("/assets/page.css");
const LANGUAGE: Language = Language::French;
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
    let schedule = use_hook(|| sample::schedule(LANGUAGE, local_time::now().date()));
    rsx! { LiveScreen {
        schedule,
        line: Line::Simulated(page_parameters::answer()),
        on_change: |_| {},
    } }
}

#[component]
fn FamilyTablet() -> Element {
    let texts = ScreenTexts::of(LANGUAGE);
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
        Connection::Starting => rsx! { p { class: "notice", {texts.pairing.connecting} } },
        Connection::Unpaired => rsx! {
            PairingForm {
                language: LANGUAGE,
                on_paired: move |()| {
                    connection.set(Connection::Starting);
                    follow.restart();
                },
            }
        },
        Connection::Paired(state) => {
            let schedule = Schedule::from_state(state, LANGUAGE);
            rsx! {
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
    let offset: SignedDuration = use_hook(|| page_parameters::clock_offset(local_time::now()));
    let mut now: Signal<DateTime> = use_signal(|| local_time::now() + offset);
    let mut call: Signal<Option<Call>> = use_signal(|| None);
    let mut call_task: Signal<Option<Task>> = use_signal(|| None);

    use_future(move || async move {
        loop {
            TimeoutFuture::new(TICK_MILLISECONDS).await;
            now.set(local_time::now() + offset);
        }
    });

    use_effect(use_reactive((&schedule,), move |(schedule,)| {
        on_change.call(schedule.report(now(), call().as_ref()));
    }));

    let mut change = move |change: &dyn Fn(&mut Call, DateTime)| {
        if let Some(call) = call.write().as_mut() {
            change(call, local_time::now() + offset);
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
            let on_event = |event| match event {
                CallEvent::Answered => change(&|call, now| call.enter(CallPhase::Answered, now)),
                CallEvent::Connected => change(&|call, now| call.enter(CallPhase::Talking, now)),
                CallEvent::Camera(camera) => change(&|call, _| call.set_camera(camera)),
                // The family sends none.
                CallEvent::Picture(_) => {}
            };
            let explanation = match line.call(id, on_event).await {
                Ending::HungUp => None,
                Ending::Unanswered => Some(CallPhase::Unanswered),
                Ending::Failed => Some(CallPhase::Failed),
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
