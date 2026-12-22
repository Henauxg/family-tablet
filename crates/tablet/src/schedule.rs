use std::time::Duration;

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use dioxus::prelude::Asset;

use crate::contact::Contact;
use crate::day_part::DayPart;

/// What the family set up for the tablet.
#[derive(Debug, Clone, PartialEq)]
pub struct Schedule {
    pub contacts: Vec<Contact>,
    pub messages: Vec<Message>,
    pub agenda: Vec<AgendaEntry>,
    pub photos: Vec<Photo>,
    pub photo_interval: Duration,
    pub night_calls: NightCalls,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NightCalls {
    Allowed,
    #[expect(dead_code, reason = "the back-end will set it")]
    Hidden,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub text: String,
    pub author: Contact,
    pub event_time: NaiveDateTime,
    pub appears_at: NaiveDateTime,
    pub shown_for: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaEntry {
    pub date: NaiveDate,
    pub time: NaiveTime,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Photo {
    pub image: Asset,
    pub caption: String,
}

/// What the panel beside the clock shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Panel<'schedule> {
    Message(&'schedule Message),
    Agenda(&'schedule [AgendaEntry]),
    Photo(&'schedule Photo),
    Empty,
}

impl Message {
    fn is_shown_at(&self, now: NaiveDateTime) -> bool {
        (now - self.appears_at)
            .to_std()
            .is_ok_and(|elapsed| elapsed < self.shown_for)
    }
}

impl Schedule {
    /// A message comes first, then the agenda in the evening, then the photos.
    pub fn panel_at(&self, now: NaiveDateTime) -> Panel<'_> {
        if let Some(message) = self
            .messages
            .iter()
            .find(|message| message.is_shown_at(now))
        {
            return Panel::Message(message);
        }
        if DayPart::at(now.time()) == DayPart::Evening && !self.agenda.is_empty() {
            return Panel::Agenda(&self.agenda);
        }
        self.photo_at(now).map_or(Panel::Empty, Panel::Photo)
    }

    fn photo_at(&self, now: NaiveDateTime) -> Option<&Photo> {
        let seconds = u64::try_from(now.and_utc().timestamp()).ok()?;
        let turn = seconds.checked_div(self.photo_interval.as_secs())?;
        let count = u64::try_from(self.photos.len()).ok()?;
        let index = usize::try_from(turn.checked_rem(count)?).ok()?;
        self.photos.get(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;

    fn at(hour: u32, minute: u32) -> NaiveDateTime {
        today().and_hms_opt(hour, minute, 0).unwrap()
    }

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 22).unwrap()
    }

    #[test]
    fn a_message_replaces_the_photos_between_its_two_times() {
        let schedule = sample::schedule(today());
        assert!(matches!(schedule.panel_at(at(11, 59)), Panel::Photo(_)));
        assert!(matches!(schedule.panel_at(at(12, 0)), Panel::Message(_)));
        assert!(matches!(schedule.panel_at(at(16, 59)), Panel::Message(_)));
        assert!(matches!(schedule.panel_at(at(17, 0)), Panel::Photo(_)));
    }

    #[test]
    fn the_agenda_shows_in_the_evening() {
        let schedule = sample::schedule(today());
        assert!(matches!(schedule.panel_at(at(19, 30)), Panel::Agenda(_)));
    }

    #[test]
    fn photos_take_turns() {
        let schedule = sample::schedule(today());
        let first = schedule.photo_at(at(10, 0)).unwrap();
        let next = schedule
            .photo_at(at(10, 0) + schedule.photo_interval)
            .unwrap();
        assert_ne!(first.caption, next.caption);
    }

    #[test]
    fn no_photo_leaves_the_panel_empty() {
        let schedule = Schedule {
            photos: Vec::new(),
            ..sample::schedule(today())
        };
        assert_eq!(schedule.panel_at(at(10, 0)), Panel::Empty);
    }
}
