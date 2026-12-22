use std::time::Duration;

use chrono::{NaiveDate, NaiveDateTime, TimeDelta};
use family_tablet_model::{
    Event, NightCalls, Photo, PhotoInterval, TabletReport, TabletState, paths,
};

use crate::call::Call;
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
    pub photos: Vec<ScreenPhoto>,
    pub photo_interval: PhotoInterval,
    pub night_calls: NightCalls,
}

/// A photo and the address of its image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreenPhoto {
    pub photo: Photo,
    pub image: String,
}

impl From<Photo> for ScreenPhoto {
    fn from(photo: Photo) -> Self {
        Self {
            image: paths::photo_image(photo.id),
            photo,
        }
    }
}

/// What the panel beside the clock shows.
#[derive(Debug, Clone, PartialEq)]
pub enum Panel<'schedule> {
    Message(&'schedule Event),
    Agenda(Vec<&'schedule Event>),
    Photo(&'schedule ScreenPhoto),
    Empty,
}

impl Schedule {
    pub fn from_state(state: TabletState) -> Self {
        Self {
            contacts: state.contacts.into_iter().map(Contact::from).collect(),
            events: state.events,
            photos: state.photos.into_iter().map(ScreenPhoto::from).collect(),
            photo_interval: state.settings.photo_interval,
            night_calls: state.settings.night_calls,
        }
    }

    /// Only what was on the screen that `report` tells of, so at its time it shows the same.
    pub fn from_report(report: &TabletReport) -> Self {
        Self {
            contacts: report.contacts.iter().cloned().map(Contact::from).collect(),
            events: report.events.clone(),
            photos: report
                .photo
                .clone()
                .map(ScreenPhoto::from)
                .into_iter()
                .collect(),
            photo_interval: PhotoInterval::DEFAULT,
            night_calls: report.night_calls,
        }
    }

    /// What is on the screen at `now`.
    pub fn report(&self, now: NaiveDateTime, call: Option<&Call>) -> TabletReport {
        let panel = match DayPart::at(now.time()) {
            DayPart::Morning | DayPart::Afternoon | DayPart::Evening => self.panel_at(now),
            DayPart::Night => Panel::Empty,
        };
        let (events, photo) = match panel {
            Panel::Message(event) => (vec![event.clone()], None),
            Panel::Agenda(events) => (events.into_iter().cloned().collect(), None),
            Panel::Photo(photo) => (Vec::new(), Some(photo.photo.clone())),
            Panel::Empty => (Vec::new(), None),
        };
        TabletReport {
            time: now,
            events,
            photo,
            contacts: self
                .contacts
                .iter()
                .map(|contact| contact.card.clone())
                .collect(),
            night_calls: self.night_calls,
            call: call.map(Call::report),
        }
    }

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
        turn(&self.photos, self.photo_interval.duration(), now).map_or(Panel::Empty, Panel::Photo)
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
    use family_tablet_model::{Caption, PhotoId, TabletSettings};

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 22).unwrap()
    }

    fn at(hour: u32, minute: u32) -> NaiveDateTime {
        today().and_hms_opt(hour, minute, 0).unwrap()
    }

    /// The sample's messages, with three photos.
    fn schedule() -> Schedule {
        let photo = |id| Photo {
            id: PhotoId::new(id),
            caption: Caption::default(),
        };
        Schedule::from_state(TabletState {
            events: sample::events(today()),
            contacts: sample::contacts()
                .into_iter()
                .map(|contact| contact.card)
                .collect(),
            photos: [1, 2, 3].map(photo).to_vec(),
            settings: TabletSettings::default(),
        })
    }

    #[test]
    fn a_message_replaces_the_photos_between_its_two_times() {
        let schedule = schedule();
        assert!(matches!(schedule.panel_at(at(11, 59)), Panel::Photo(_)));
        assert!(matches!(schedule.panel_at(at(12, 0)), Panel::Message(_)));
        assert!(matches!(schedule.panel_at(at(16, 59)), Panel::Message(_)));
        assert!(matches!(schedule.panel_at(at(17, 0)), Panel::Photo(_)));
    }

    #[test]
    fn the_evening_shows_the_next_days_only() {
        let schedule = schedule();
        let Panel::Agenda(agenda) = schedule.panel_at(at(19, 30)) else {
            panic!("the evening shows the agenda");
        };
        assert_eq!(agenda.len(), 3);
        assert!(agenda.iter().all(|event| event.draft.time.date() > today()));
    }

    #[test]
    fn messages_shown_together_take_turns() {
        let mut schedule = schedule();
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
        let schedule = schedule();
        let next = at(10, 0) + schedule.photo_interval.duration();
        assert_ne!(schedule.panel_at(at(10, 0)), schedule.panel_at(next));
    }

    #[test]
    fn no_photo_leaves_the_panel_empty() {
        let schedule = Schedule {
            photos: Vec::new(),
            ..schedule()
        };
        assert_eq!(schedule.panel_at(at(10, 0)), Panel::Empty);
    }

    #[test]
    fn a_report_shows_the_same_screen() {
        let schedule = schedule();
        for minute in 0..24 * 60 {
            let now = at(0, 0) + TimeDelta::minutes(minute);
            let report = schedule.report(now, None);
            let shown = Schedule::from_report(&report);
            assert_eq!(shown.report(now, None), report, "at {now}");
            if DayPart::at(now.time()) != DayPart::Night {
                assert_eq!(shown.panel_at(now), schedule.panel_at(now), "at {now}");
            }
        }
    }
}
