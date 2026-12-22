//! The parameters in the page's address, which show the screen in a chosen state.

use chrono::{NaiveDateTime, NaiveTime, TimeDelta};
use web_sys::UrlSearchParams;

use crate::call::Outcome;

/// Starts the page at another time of day, as in `?heure=14:05`.
const TIME: &str = "heure";
/// Leaves the simulated calls unanswered, with `?reponse=non`.
const ANSWER: &str = "reponse";
const NO: &str = "non";

/// How far the page's clock is from the real one: zero without the parameter.
pub fn clock_offset(now: NaiveDateTime) -> TimeDelta {
    requested_time().map_or(TimeDelta::zero(), |time| now.date().and_time(time) - now)
}

pub fn call_outcome() -> Outcome {
    match parameter(ANSWER).as_deref() {
        Some(NO) => Outcome::Unanswered,
        _ => Outcome::Answered,
    }
}

fn requested_time() -> Option<NaiveTime> {
    NaiveTime::parse_from_str(&parameter(TIME)?, "%H:%M").ok()
}

fn parameter(name: &str) -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    UrlSearchParams::new_with_str(&search).ok()?.get(name)
}
