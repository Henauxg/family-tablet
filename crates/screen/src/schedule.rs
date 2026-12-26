use std::time::Duration;

use family_tablet_model::{
    Event, Language, NightCalls, Photo, PhotoInterval, TabletHangUp, TabletReport, TabletState,
    paths,
};
use jiff::civil::DateTime;
use jiff::tz::TimeZone;

use crate::call::Call;
use crate::contact::Contact;
use crate::day_part::DayPart;

/// Messages shown at the same time take turns.
const MESSAGE_INTERVAL: Duration = Duration::from_secs(20);

/// Everything the screen shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Schedule {
    pub language: Language,
    pub contacts: Vec<Contact>,
    /// By day.
    pub events: Vec<Event>,
    pub photos: Vec<ScreenPhoto>,
    pub photo_interval: PhotoInterval,
    pub night_calls: NightCalls,
    pub tablet_hang_up: TabletHangUp,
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
    Photo(&'schedule ScreenPhoto),
    Empty,
}

impl Schedule {
    /// `own` is the language of the tablet itself.
    pub fn from_state(state: TabletState, own: Language) -> Self {
        Self {
            language: state.settings.language.on_tablet(own),
            contacts: state.contacts.into_iter().map(Contact::from).collect(),
            events: state.events,
            photos: state.photos.into_iter().map(ScreenPhoto::from).collect(),
            photo_interval: state.settings.photo_interval,
            night_calls: state.settings.night_calls,
            tablet_hang_up: state.settings.tablet_hang_up,
        }
    }

    /// Only what was on the screen that `report` tells of, so at its time it shows the same.
    pub fn from_report(report: &TabletReport) -> Self {
        Self {
            language: report.language,
            contacts: report.contacts.iter().cloned().map(Contact::from).collect(),
            events: report.message.clone().into_iter().collect(),
            photos: report
                .photo
                .clone()
                .map(ScreenPhoto::from)
                .into_iter()
                .collect(),
            photo_interval: PhotoInterval::DEFAULT,
            night_calls: report.night_calls,
            tablet_hang_up: report.tablet_hang_up,
        }
    }

    /// What is on the screen at `now`.
    pub fn report(&self, now: DateTime, call: Option<&Call>) -> TabletReport {
        let panel = match DayPart::at(now.time()) {
            DayPart::Morning | DayPart::Afternoon | DayPart::Evening => self.panel_at(now),
            DayPart::Night => Panel::Empty,
        };
        let (message, photo) = match panel {
            Panel::Message(event) => (Some(event.clone()), None),
            Panel::Photo(photo) => (None, Some(photo.photo.clone())),
            Panel::Empty => (None, None),
        };
        TabletReport {
            language: self.language,
            time: now,
            message,
            photo,
            contacts: self
                .contacts
                .iter()
                .map(|contact| contact.card.clone())
                .collect(),
            night_calls: self.night_calls,
            tablet_hang_up: self.tablet_hang_up,
            call: call.map(Call::report),
        }
    }

    /// A message comes before the photos, and only between its two times.
    pub fn panel_at(&self, now: DateTime) -> Panel<'_> {
        let messages: Vec<&Event> = self
            .events
            .iter()
            .filter(|event| event.draft.display.contains(now))
            .collect();
        if let Some(message) = turn(&messages, MESSAGE_INTERVAL, now) {
            return Panel::Message(message);
        }
        turn(&self.photos, self.photo_interval.duration(), now).map_or(Panel::Empty, Panel::Photo)
    }
}

/// The item whose turn it is at `now`, when each one lasts `interval`.
fn turn<T>(items: &[T], interval: Duration, now: DateTime) -> Option<&T> {
    let moment = TimeZone::UTC.to_timestamp(now).ok()?;
    let seconds = u64::try_from(moment.as_second()).ok()?;
    let turn = seconds.checked_div(interval.as_secs())?;
    let count = u64::try_from(items.len()).ok()?;
    let index = usize::try_from(turn.checked_rem(count)?).ok()?;
    items.get(index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;
    use family_tablet_model::{Caption, PhotoId, TabletLanguage, TabletSettings};
    use jiff::civil::{self, Date};

    fn today() -> Date {
        civil::date(2026, 12, 22)
    }

    fn at(hour: i8, minute: i8) -> DateTime {
        today().at(hour, minute, 0, 0)
    }

    /// The sample's messages, with three photos.
    fn schedule() -> Schedule {
        let photo = |id| Photo {
            id: PhotoId::new(id),
            caption: Caption::default(),
        };
        let state = TabletState {
            events: sample::events(Language::French, today()),
            contacts: sample::contacts()
                .into_iter()
                .map(|contact| contact.card)
                .collect(),
            photos: [1, 2, 3].map(photo).to_vec(),
            settings: TabletSettings::default(),
        };
        Schedule::from_state(state, Language::French)
    }

    #[test]
    fn the_screen_is_in_the_language_that_the_family_chose() {
        for (chosen, shown) in [
            (TabletLanguage::Fixed(Language::German), Language::German),
            (TabletLanguage::Automatic, Language::Spanish),
        ] {
            let state = TabletState {
                settings: TabletSettings {
                    language: chosen,
                    ..TabletSettings::default()
                },
                ..TabletState::default()
            };
            let report = Schedule::from_state(state, Language::Spanish).report(at(13, 20), None);
            assert_eq!(report.language, shown);
            assert_eq!(Schedule::from_report(&report).language, shown);
        }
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
    fn the_next_days_messages_wait_for_their_time() {
        let schedule = schedule();
        let tomorrow = today().tomorrow().unwrap();
        assert!(
            schedule
                .events
                .iter()
                .any(|event| event.draft.day == tomorrow)
        );
        assert!(matches!(schedule.panel_at(at(19, 30)), Panel::Photo(_)));
        let morning = tomorrow.at(7, 0, 0, 0);
        assert!(matches!(schedule.panel_at(morning), Panel::Message(_)));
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
        use jiff::ToSpan;

        let schedule = Schedule {
            night_calls: NightCalls::Hidden,
            tablet_hang_up: TabletHangUp::Allowed,
            language: Language::German,
            ..schedule()
        };
        for minute in 0..24 * 60 {
            let now = at(0, 0) + minute.minutes();
            let report = schedule.report(now, None);
            let shown = Schedule::from_report(&report);
            assert_eq!(shown.report(now, None), report, "at {now}");
            if DayPart::at(now.time()) != DayPart::Night {
                assert_eq!(shown.panel_at(now), schedule.panel_at(now), "at {now}");
            }
        }
    }
}
