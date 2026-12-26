use family_tablet_model::Language;
use jiff::civil::Date;

use crate::day_part::DayPart;
use crate::texts::{english, french, german, italian, spanish};

/// Every text of the tablet, in one language. Its user reads them, except for `pairing`.
///
/// A text with a name, a number or a date is a function, because the order of the words differs
/// from one language to another.
#[derive(Debug)]
pub struct ScreenTexts {
    pub part_of_day: fn(DayPart) -> &'static str,
    /// The date under the clock.
    pub date: fn(Date) -> String,
    /// The name of a day as seen from `today`.
    pub relative_day: fn(date: Date, today: Date) -> String,
    /// The text with unbreakable spaces, where a line may not end.
    pub unbroken: fn(&str) -> String,
    pub message_from: fn(author: &str) -> String,
    pub call: CallTexts,
    pub pairing: PairingTexts,
    pub sample: SampleTexts,
}

/// A call from the tablet. The functions with a text take the contact's name.
#[derive(Debug)]
pub struct CallTexts {
    /// Above the contact's name, on the button that calls.
    pub start: &'static str,
    pub ringing: fn(&str) -> String,
    pub ringing_detail: fn(&str) -> String,
    pub answered: fn(&str) -> String,
    pub answered_detail: &'static str,
    pub talking: fn(&str) -> String,
    pub talk_time: fn(whole_minutes: i64) -> String,
    pub unanswered: fn(&str) -> String,
    pub failed: &'static str,
    pub try_later: &'static str,
    /// While the tablet's camera is on.
    pub sees_you: fn(&str) -> String,
    pub cancel: &'static str,
    pub hang_up: &'static str,
    pub back: &'static str,
}

/// The form that connects the tablet. The family reads it, once.
#[derive(Debug)]
pub struct PairingTexts {
    pub connecting: &'static str,
    pub title: &'static str,
    pub code: &'static str,
    pub connect: &'static str,
    pub unreachable: &'static str,
    pub too_many_attempts: &'static str,
    pub wrong_code: &'static str,
}

/// The demo's captions and messages.
#[derive(Debug)]
pub struct SampleTexts {
    pub sea: &'static str,
    pub chalet: &'static str,
    pub garden: &'static str,
    pub birthday: &'static str,
    /// At 3 pm.
    pub visit: &'static str,
    /// At 10 am.
    pub call: &'static str,
    /// At 4 pm.
    pub shopping: &'static str,
    pub dinner: &'static str,
}

impl ScreenTexts {
    pub fn of(language: Language) -> &'static Self {
        match language {
            Language::English => &english::TEXTS,
            Language::French => &french::TEXTS,
            Language::German => &german::TEXTS,
            Language::Spanish => &spanish::TEXTS,
            Language::Italian => &italian::TEXTS,
        }
    }
}
