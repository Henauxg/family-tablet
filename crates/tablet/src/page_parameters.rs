//! The parameters in the page's address, which show the screen in a chosen state.

use jiff::SignedDuration;
use jiff::civil::{DateTime, Time};
use web_sys::UrlSearchParams;

use crate::line::Answer;

/// Shows made-up data, with `?demo`. No connection is needed.
const DEMO: &str = "demo";
/// Starts the page at another time of day, as in `?demo&heure=14:05`.
const TIME: &str = "heure";
/// Leaves the demo's calls unanswered, with `?demo&reponse=non`.
const ANSWER: &str = "reponse";
const NO: &str = "non";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataSource {
    Demo,
    Family,
}

pub fn data_source() -> DataSource {
    match parameter(DEMO) {
        Some(_) => DataSource::Demo,
        None => DataSource::Family,
    }
}

/// How far the page's clock is from the real one: zero without the parameter.
pub fn clock_offset(now: DateTime) -> SignedDuration {
    requested_time().map_or(SignedDuration::ZERO, |time| {
        now.date().to_datetime(time).duration_since(now)
    })
}

pub fn answer() -> Answer {
    match parameter(ANSWER).as_deref() {
        Some(NO) => Answer::No,
        _ => Answer::Yes,
    }
}

fn requested_time() -> Option<Time> {
    Time::strptime("%H:%M", parameter(TIME)?).ok()
}

fn parameter(name: &str) -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    UrlSearchParams::new_with_str(&search).ok()?.get(name)
}
