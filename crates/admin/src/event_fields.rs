use std::iter;

use family_tablet_model::{DisplayPeriod, EventDraft, EventText, EventTextError};
use family_tablet_screen::{DayPart, ScreenTexts};
use jiff::civil::{Date, DateTime, Time};

use crate::stay::Stay;
use crate::texts::EventTexts;

const DAY: &str = "%Y-%m-%d";
const MOMENT: &str = "%Y-%m-%dT%H:%M";

/// A title that the message has on the tablet, from `first_day` on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownTitle {
    pub text: String,
    pub first_day: Date,
    /// It is still there on the next day.
    pub lasts: bool,
}

/// The form's fields, as the browser's inputs hold them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventFields {
    pub text: String,
    day: String,
    /// The last whole date that `day` held: the input is empty while a date is typed.
    known_day: Date,
    appears_at: String,
    appearance: Appearance,
    disappears_at: String,
    /// `None` when the user gives the exact date.
    stay: Option<Stay>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Appearance {
    /// It moves with the event's day.
    FollowsDay,
    Typed,
}

impl EventFields {
    /// Empty, for today, or for tomorrow once the tablet shows its night screen.
    pub fn new(now: DateTime) -> Self {
        let appears_at = DayPart::after_night(now);
        let mut fields = Self {
            text: String::new(),
            day: appears_at.strftime(DAY).to_string(),
            known_day: appears_at.date(),
            appears_at: appears_at.strftime(MOMENT).to_string(),
            appearance: Appearance::FollowsDay,
            disappears_at: String::new(),
            stay: Some(Stay::EndOfDay),
        };
        fields.apply_stay();
        fields
    }

    pub fn from_draft(draft: &EventDraft) -> Self {
        let (appears_at, disappears_at) =
            (draft.display.appears_at(), draft.display.disappears_at());
        Self {
            text: draft.text.as_str().to_owned(),
            day: draft.day.strftime(DAY).to_string(),
            known_day: draft.day,
            appears_at: appears_at.strftime(MOMENT).to_string(),
            appearance: Appearance::FollowsDay,
            disappears_at: disappears_at.strftime(MOMENT).to_string(),
            stay: Stay::ALL
                .into_iter()
                .find(|stay| stay.end(appears_at) == disappears_at),
        }
    }

    /// The tablet shows a message in one flow, so the text has no line break.
    pub fn set_text(&mut self, text: &str) {
        self.text = text.replace(['\r', '\n'], " ");
    }

    /// The message's title on the tablet, when it appears.
    pub fn heading(&self, tablet_texts: &ScreenTexts, texts: &EventTexts, now: DateTime) -> String {
        let Some(day) = parse_day(&self.day) else {
            return texts.which_day.to_owned();
        };
        let appears_at = moment(&self.appears_at).map_or(now, |appears_at| appears_at.max(now));
        (tablet_texts.relative_day)(day, DayPart::after_night(appears_at).date())
    }

    /// Says which titles the message has while it is on screen: they follow the date.
    pub fn headings_sentence(
        &self,
        tablet_texts: &ScreenTexts,
        texts: &EventTexts,
        now: DateTime,
    ) -> Option<String> {
        use jiff::ToSpan;

        let (day, display) = (parse_day(&self.day)?, self.period(texts, now).ok()?);
        let first = first_shown(now, display).date();
        let is_shown = |date: &Date| {
            DayPart::after_night(date.to_datetime(Time::midnight())) < display.disappears_at()
        };
        // The dates on which `ScreenTexts::relative_day` changes its words.
        let changes = [
            day.checked_sub(6.days()).ok(),
            day.yesterday().ok(),
            Some(day),
            day.tomorrow().ok(),
        ];
        let changes = changes.into_iter().flatten();
        let starts: Vec<Date> = iter::once(first)
            .chain(changes.filter(|date| *date > first).filter(is_shown))
            .collect();
        let headings = starts.iter().enumerate().map(|(index, start)| {
            let next = start.tomorrow().ok();
            let lasts =
                next.is_some_and(|next| starts.get(index + 1) != Some(&next) && is_shown(&next));
            ShownTitle {
                text: (tablet_texts.relative_day)(day, *start),
                first_day: *start,
                lasts,
            }
        });
        let headings: Vec<ShownTitle> = headings.collect();
        Some((texts.titles)(&headings))
    }

    pub fn day(&self) -> &str {
        &self.day
    }

    pub fn appears_at(&self) -> &str {
        &self.appears_at
    }

    pub fn disappears_at(&self) -> &str {
        &self.disappears_at
    }

    pub fn stay(&self) -> Option<Stay> {
        self.stay
    }

    pub fn set_day(&mut self, text: String, now: DateTime) {
        self.day = text;
        let Some(day) = parse_day(&self.day) else {
            return;
        };
        if let (Appearance::FollowsDay, Some(appears_at)) =
            (self.appearance, moment(&self.appears_at))
        {
            let moved = if appears_at.date() == self.known_day {
                Some(start_on(day, now))
            } else {
                // It was announced some days before: it still is.
                appears_at.checked_add(day - self.known_day).ok()
            };
            if let Some(moved) = moved {
                self.appears_at = moved.strftime(MOMENT).to_string();
            }
        }
        self.known_day = day;
        self.apply_stay();
    }

    pub fn set_appears_at(&mut self, moment: String) {
        self.appears_at = moment;
        self.appearance = Appearance::Typed;
        self.apply_stay();
    }

    pub fn set_disappears_at(&mut self, moment: String) {
        self.disappears_at = moment;
        self.stay = None;
    }

    pub fn set_stay(&mut self, stay: Option<Stay>) {
        self.stay = stay;
        self.apply_stay();
    }

    /// The event, or what is wrong with the fields, for the user.
    pub fn draft(&self, texts: &EventTexts, now: DateTime) -> Result<EventDraft, String> {
        let text = EventText::try_new(&self.text).map_err(|error| match error {
            EventTextError::Empty => texts.no_text.to_owned(),
            EventTextError::TooLong => (texts.text_too_long)(EventText::MAX_CHARACTERS),
        })?;
        Ok(EventDraft {
            text,
            day: parse_day(&self.day).ok_or(texts.no_day)?,
            display: self.period(texts, now)?,
        })
    }

    /// When the message is on screen, or why it never is, for the user.
    pub fn period(&self, texts: &EventTexts, now: DateTime) -> Result<DisplayPeriod, String> {
        let appears_at = moment(&self.appears_at).ok_or(texts.no_appearance)?;
        let disappears_at = moment(&self.disappears_at).ok_or(texts.no_disappearance)?;
        let display = DisplayPeriod::try_new(appears_at, disappears_at)
            .map_err(|_| texts.disappears_first)?;
        if disappears_at <= now {
            Err(texts.is_over.to_owned())
        } else if first_shown(now, display) >= disappears_at {
            Err(texts.is_at_night.to_owned())
        } else {
            Ok(display)
        }
    }

    fn apply_stay(&mut self) {
        if let (Some(stay), Some(appears_at)) = (self.stay, moment(&self.appears_at)) {
            self.disappears_at = stay.end(appears_at).strftime(MOMENT).to_string();
        }
    }
}

fn parse_day(text: &str) -> Option<Date> {
    Date::strptime(DAY, text).ok()
}

fn moment(text: &str) -> Option<DateTime> {
    DateTime::strptime(MOMENT, text).ok()
}

/// When a message for `day` appears by default: in the morning, or at once if that is over.
fn start_on(day: Date, now: DateTime) -> DateTime {
    let morning = DayPart::after_night(day.to_datetime(Time::midnight()));
    if day == now.date() {
        morning.max(now)
    } else {
        morning
    }
}

/// The first moment from `now` on when the tablet shows the message, if it is still to disappear.
fn first_shown(now: DateTime, display: DisplayPeriod) -> DateTime {
    DayPart::after_night(display.appears_at().max(now))
}

/// When a message shows, seen from `now`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Now,
    Later,
    Over,
}

impl Phase {
    pub fn at(now: DateTime, display: DisplayPeriod) -> Self {
        if display.disappears_at() <= now {
            Self::Over
        } else if first_shown(now, display) <= now {
            Self::Now
        } else {
            Self::Later
        }
    }
}

/// Says when the message will be on screen once saved.
pub fn display_sentence(texts: &EventTexts, now: DateTime, display: DisplayPeriod) -> String {
    let start = first_shown(now, display);
    if start <= now {
        (texts.shows_now)(display.disappears_at(), now.date())
    } else {
        (texts.shows_later)(start, display.disappears_at(), now.date())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texts::AdminTexts;
    use family_tablet_model::Language;
    use jiff::civil;

    fn texts() -> &'static EventTexts {
        &AdminTexts::of(Language::French).events
    }

    fn tablet_texts() -> &'static ScreenTexts {
        ScreenTexts::of(Language::French)
    }

    fn on(day: i8, hour: i8, minute: i8) -> DateTime {
        civil::date(2026, 12, day).at(hour, minute, 0, 0)
    }

    fn period(fields: &EventFields) -> (&str, &str) {
        (fields.appears_at(), fields.disappears_at())
    }

    #[test]
    fn a_new_message_shows_at_once_until_the_night() {
        let fields = EventFields::new(on(22, 13, 20));
        assert_eq!(fields.day(), "2026-12-22");
        assert_eq!(period(&fields), ("2026-12-22T13:20", "2026-12-22T22:00"));

        let fields = EventFields::new(on(22, 23, 2));
        assert_eq!(fields.day(), "2026-12-23");
        assert_eq!(period(&fields), ("2026-12-23T07:00", "2026-12-23T22:00"));
    }

    #[test]
    fn the_period_moves_with_the_day() {
        let now = on(22, 13, 20);
        let mut fields = EventFields::new(now);
        fields.set_day("2026-12-25".to_owned(), now);
        assert_eq!(period(&fields), ("2026-12-25T07:00", "2026-12-25T22:00"));
        fields.set_day(String::new(), now);
        assert_eq!(period(&fields), ("2026-12-25T07:00", "2026-12-25T22:00"));
        fields.set_day("2026-12-22".to_owned(), now);
        assert_eq!(period(&fields), ("2026-12-22T13:20", "2026-12-22T22:00"));
    }

    #[test]
    fn the_last_year_there_is_does_not_stop_the_form() {
        let now = on(22, 13, 20);
        let mut fields = EventFields::new(now);
        fields.set_day("9999-12-31".to_owned(), now);
        for stay in Stay::ALL {
            fields.set_stay(Some(stay));
            assert!(
                fields
                    .headings_sentence(tablet_texts(), texts(), now)
                    .is_some(),
                "{stay:?}"
            );
        }
        fields.set_appears_at("9999-12-31T23:00".to_owned());
        assert!(fields.period(texts(), now).is_err());
    }

    #[test]
    fn a_saved_announcement_stays_as_long_before_its_day() {
        let now = on(22, 13, 20);
        let draft = EventDraft {
            text: EventText::try_new("Bonjour").unwrap(),
            day: on(25, 0, 0).date(),
            display: DisplayPeriod::try_new(on(23, 9, 0), on(26, 9, 0)).unwrap(),
        };
        let mut fields = EventFields::from_draft(&draft);
        assert_eq!(fields.stay(), Some(Stay::ThreeDays));
        assert_eq!(fields.draft(texts(), now).unwrap(), draft);
        fields.set_day("2026-12-27".to_owned(), now);
        assert_eq!(period(&fields), ("2026-12-25T09:00", "2026-12-28T09:00"));
    }

    #[test]
    fn what_the_user_types_stays() {
        let now = on(22, 13, 20);
        let mut fields = EventFields::new(now);
        fields.set_stay(Some(Stay::ThreeHours));
        fields.set_appears_at("2026-12-23T09:00".to_owned());
        assert_eq!(fields.disappears_at(), "2026-12-23T12:00");
        fields.set_day("2026-12-25".to_owned(), now);
        assert_eq!(period(&fields), ("2026-12-23T09:00", "2026-12-23T12:00"));

        fields.set_disappears_at("2026-12-24T18:00".to_owned());
        assert_eq!(fields.stay(), None);
        fields.set_appears_at("2026-12-23T10:00".to_owned());
        assert_eq!(fields.disappears_at(), "2026-12-24T18:00");
    }

    #[test]
    fn a_period_that_never_shows_is_refused() {
        let now = on(22, 13, 20);
        let mut fields = EventFields::new(now);
        assert!(fields.draft(texts(), now).is_err(), "the text is empty");
        fields.text = "Bonjour".to_owned();
        assert!(fields.draft(texts(), now).is_ok());

        fields.set_disappears_at("2026-12-22T13:20".to_owned());
        assert!(
            fields.draft(texts(), now).is_err(),
            "it disappears as it appears"
        );

        fields.set_appears_at("2026-12-22T09:00".to_owned());
        assert!(fields.draft(texts(), now).is_err(), "the period is over");

        fields.set_appears_at("2026-12-22T23:00".to_owned());
        fields.set_disappears_at("2026-12-23T07:00".to_owned());
        assert!(fields.draft(texts(), now).is_err(), "it is night");
        fields.set_disappears_at("2026-12-23T07:01".to_owned());
        assert!(fields.draft(texts(), now).is_ok());
    }

    #[test]
    fn the_heading_is_the_one_seen_when_the_message_appears() {
        let now = on(22, 13, 20);
        let mut fields = EventFields::new(now);
        assert_eq!(fields.heading(tablet_texts(), texts(), now), "Aujourd’hui");
        fields.set_appears_at("2026-12-22T13:00".to_owned());
        fields.set_day("2026-12-23".to_owned(), now);
        assert_eq!(
            fields.heading(tablet_texts(), texts(), now),
            "Demain, mercredi"
        );
        fields.set_appears_at("2026-12-22T22:30".to_owned());
        assert_eq!(fields.heading(tablet_texts(), texts(), now), "Aujourd’hui");
        fields.set_day(String::new(), now);
        assert_eq!(
            fields.heading(tablet_texts(), texts(), now),
            "Quel jour\u{a0}?"
        );
    }

    #[test]
    fn the_titles_follow_the_date_while_the_message_shows() {
        let now = on(22, 13, 20);
        let mut fields = EventFields::new(now);
        let sentence = |fields: &EventFields| {
            let sentence = fields
                .headings_sentence(tablet_texts(), texts(), now)
                .unwrap();
            sentence.replace('\u{a0}', " ")
        };
        assert_eq!(sentence(&fields), "Titre : « Aujourd’hui » le 22 décembre.");
        fields.set_day("2026-12-23".to_owned(), now);
        assert_eq!(sentence(&fields), "Titre : « Aujourd’hui » le 23 décembre.");
        fields.set_stay(Some(Stay::ThreeDays));
        assert_eq!(
            sentence(&fields),
            "Titre : « Aujourd’hui » le 23 décembre, puis « Mercredi 23 décembre » dès le 24 décembre."
        );

        fields.set_day("2026-12-30".to_owned(), now);
        fields.set_appears_at("2026-12-22T09:00".to_owned());
        fields.set_disappears_at("2026-12-30T22:00".to_owned());
        assert_eq!(
            sentence(&fields),
            "Titre : « Mercredi 30 décembre » dès le 22 décembre, \
             puis « Mercredi » dès le 24 décembre, puis « Demain, mercredi » le 29 décembre, \
             puis « Aujourd’hui » le 30 décembre."
        );
        fields.set_day(String::new(), now);
        assert_eq!(fields.headings_sentence(tablet_texts(), texts(), now), None);
    }

    #[test]
    fn the_sentence_and_the_phase_know_the_night() {
        let display = DisplayPeriod::try_new(on(22, 21, 2), on(23, 9, 0)).unwrap();
        assert_eq!(
            display_sentence(texts(), on(22, 21, 30), display),
            "S’affichera tout de suite, jusqu’au mercredi 23 décembre à 9\u{a0}h."
        );
        assert_eq!(
            display_sentence(texts(), on(22, 23, 2), display),
            "S’affichera à partir du mercredi 23 décembre à 7\u{a0}h, jusqu’à 9\u{a0}h."
        );
        assert_eq!(Phase::at(on(22, 21, 30), display), Phase::Now);
        assert_eq!(Phase::at(on(22, 23, 2), display), Phase::Later);
        assert_eq!(Phase::at(on(23, 9, 0), display), Phase::Over);
    }

    #[test]
    fn the_sentence_reads_well_in_the_other_languages() {
        let sentence = |language: Language, start: DateTime, end: DateTime| {
            let display = DisplayPeriod::try_new(start, end).unwrap();
            let texts = &AdminTexts::of(language).events;
            display_sentence(texts, on(22, 13, 20), display).replace('\u{a0}', " ")
        };
        let (start, end) = (on(23, 10, 0), on(23, 22, 0));
        assert_eq!(
            sentence(Language::English, start, end),
            "Will show from Wednesday 23 December at 10 am until 10 pm."
        );
        assert_eq!(
            sentence(Language::German, start, end),
            "Wird von Mittwoch, 23. Dezember, 10 Uhr bis 22 Uhr angezeigt."
        );
        assert_eq!(
            sentence(Language::Spanish, start, end),
            "Se mostrará desde el miércoles 23 de diciembre a las 10:00 hasta las 22:00."
        );
        assert_eq!(
            sentence(Language::Italian, start, end),
            "Sarà sullo schermo dalle 10:00 di mercoledì 23 dicembre fino alle 22:00."
        );
        assert_eq!(
            sentence(Language::Italian, on(22, 13, 0), end),
            "Sarà sullo schermo da subito, fino alle 22:00 di mercoledì 23 dicembre."
        );
    }

    #[test]
    fn an_italian_title_has_the_article_of_its_day() {
        let title = |day, lasts| ShownTitle {
            text: "Oggi".to_owned(),
            first_day: civil::date(2026, 12, day),
            lasts,
        };
        let texts = &AdminTexts::of(Language::Italian).events;
        assert_eq!(
            (texts.titles)(&[title(7, false), title(8, false), title(11, true)]),
            "Titolo: «Oggi» il 7 dicembre, poi «Oggi» l’8 dicembre, poi «Oggi» dall’11 dicembre."
        );
    }
}
