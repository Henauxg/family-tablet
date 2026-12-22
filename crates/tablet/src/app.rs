use chrono::{Local, NaiveDateTime, TimeDelta};
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

use crate::call::Call;
use crate::call_screen::CallScreen;
use crate::contact::Contact;
use crate::day_part::DayPart;
use crate::home_screen::HomeScreen;
use crate::night_screen::NightScreen;
use crate::{page_parameters, sample};

const STYLE: Asset = asset!("/assets/screen.css");
const TICK_MILLISECONDS: u32 = 1_000;

#[component]
pub fn App() -> Element {
    let offset: TimeDelta = use_hook(|| page_parameters::clock_offset(Local::now().naive_local()));
    let mut now: Signal<NaiveDateTime> = use_signal(|| Local::now().naive_local() + offset);
    let mut call: Signal<Option<Call>> = use_signal(|| None);
    let schedule = use_hook(|| sample::schedule(now.peek().date()));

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
        )))
    };

    rsx! {
        document::Stylesheet { href: STYLE }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1" }
        if let Some(call_in_progress) = call() {
            CallScreen { call: call_in_progress, now: now(), on_end: move |()| call.set(None) }
        } else if DayPart::at(now().time()) == DayPart::Night {
            NightScreen { now: now(), schedule: schedule.clone(), on_call }
        } else {
            HomeScreen { now: now(), schedule: schedule.clone(), on_call }
        }
    }
}
