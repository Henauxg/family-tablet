use std::time::Duration;

use chrono::{NaiveDate, NaiveDateTime, TimeDelta};
use dioxus::prelude::Asset;
use family_tablet_model::Event;

use crate::contact::Contact;
use crate::day_part::DayPart;

/// Messages shown at the same time take turns.
const MESSAGE_INTERVAL: Duration = Duration::from_secs(20);
/// What fits beside the clock, even with long texts.
const AGENDA_LENGTH: usize = 3;
const AGENDA_DAYS: TimeDelta = TimeDelta::days(7);

/// Everything the screen shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Schedule {
    pub contacts: Vec<Contact>,
    /// By time.
    pub events: Vec<Event>,
    pub photos: Vec<Photo>,
    pub photo_interval: Duration,
    pub night_calls: NightCalls,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NightCalls {
    Allowed,
    Hidden,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Photo {
    pub image: Asset,
    pub caption: String,
}

/// What the panel beside the clock shows.
#[derive(Debug, Clone, PartialEq)]
pub enum Panel<'schedule> {
    Message(&'schedule Event),
    Agenda(Vec<&'schedule Event>),
    Photo(&'schedule Photo),
    Empty,
}

impl Schedule {
    /// A message comes first, then the next days' agenda in the evening, then the photos.
    pub fn panel_at(&self, now: NaiveDateTime) -> Panel<'_> {
        let messages: Vec<&Event> = self
            .events
            .iter()
            .filter(|event| event.draft.display.contains(now))
            .collect();
        if let Some(message) = turn(&messages, MESSAGE_INTERVAL, now) {
            return Panel::Message(message);
        }
        let agenda = self.agenda_after(now.date());
        if DayPart::at(now.time()) == DayPart::Evening && !agenda.is_empty() {
            return Panel::Agenda(agenda);
        }
        turn(&self.photos, self.photo_interval, now).map_or(Panel::Empty, Panel::Photo)
    }

    fn agenda_after(&self, today: NaiveDate) -> Vec<&Event> {
        self.events
            .iter()
            .filter(|event| {
                let date = event.draft.time.date();
                date > today && date - today < AGENDA_DAYS
            })
            .take(AGENDA_LENGTH)
            .collect()
    }
}

/// The item whose turn it is at `now`, when each one lasts `interval`.
fn turn<T>(items: &[T], interval: Duration, now: NaiveDateTime) -> Option<&T> {
    let seconds = u64::try_from(now.and_utc().timestamp()).ok()?;
    let turn = seconds.checked_div(interval.as_secs())?;
    let count = u64::try_from(items.len()).ok()?;
    let index = usize::try_from(turn.checked_rem(count)?).ok()?;
    items.get(index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 22).unwrap()
    }

    fn at(hour: u32, minute: u32) -> NaiveDateTime {
        today().and_hms_opt(hour, minute, 0).unwrap()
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
    fn the_evening_shows_the_next_days_only() {
        let schedule = sample::schedule(today());
        let Panel::Agenda(agenda) = schedule.panel_at(at(19, 30)) else {
            panic!("the evening shows the agenda");
        };
        assert_eq!(agenda.len(), 3);
        assert!(agenda.iter().all(|event| event.draft.time.date() > today()));
    }

    #[test]
    fn messages_shown_together_take_turns() {
        let mut schedule = sample::schedule(today());
        let mut second = schedule.events.first().unwrap().clone();
        second.author = "Paul".to_owned();
        schedule.events.insert(1, second);
        assert_ne!(
            schedule.panel_at(at(14, 0)),
            schedule.panel_at(at(14, 0) + MESSAGE_INTERVAL)
        );
    }

    #[test]
    fn photos_take_turns() {
        let schedule = sample::schedule(today());
        let next = at(10, 0) + schedule.photo_interval;
        assert_ne!(schedule.panel_at(at(10, 0)), schedule.panel_at(next));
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
