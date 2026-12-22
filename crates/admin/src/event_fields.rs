use chrono::{NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, Timelike};
use family_tablet_model::{DisplayPeriod, EventDraft, EventText, EventTextError};
use family_tablet_screen::french;

const DATE: &str = "%Y-%m-%d";
const TIME: &str = "%H:%M";
const MOMENT: &str = "%Y-%m-%dT%H:%M";
const SHOWN_BEFORE: TimeDelta = TimeDelta::hours(3);
const SHOWN_AFTER: TimeDelta = TimeDelta::hours(2);

/// The form's fields, as the browser's inputs hold them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventFields {
    pub text: String,
    date: String,
    time: String,
    appears_at: String,
    disappears_at: String,
    period: PeriodChoice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PeriodChoice {
    /// The period follows the event's time.
    Automatic,
    Chosen,
}

impl EventFields {
    /// Empty, for the next full hour.
    pub fn new(now: NaiveDateTime) -> Self {
        let next_hour = now + TimeDelta::hours(1) - TimeDelta::minutes(i64::from(now.minute()));
        let mut fields = Self {
            text: String::new(),
            date: next_hour.format(DATE).to_string(),
            time: next_hour.format(TIME).to_string(),
            appears_at: String::new(),
            disappears_at: String::new(),
            period: PeriodChoice::Automatic,
        };
        fields.follow_event_time();
        fields
    }

    pub fn from_draft(draft: &EventDraft) -> Self {
        Self {
            text: draft.text.as_str().to_owned(),
            date: draft.time.format(DATE).to_string(),
            time: draft.time.format(TIME).to_string(),
            appears_at: draft.display.appears_at().format(MOMENT).to_string(),
            disappears_at: draft.display.disappears_at().format(MOMENT).to_string(),
            period: PeriodChoice::Chosen,
        }
    }

    /// The tablet shows a message in one flow, so the text has no line break.
    pub fn set_text(&mut self, text: &str) {
        self.text = text.replace(['\r', '\n'], " ");
    }

    /// The message's title on the tablet, when it appears.
    pub fn heading(&self, now: NaiveDateTime) -> String {
        let Some(time) = self.event_time() else {
            return "Quel jour, à quelle heure ?".to_owned();
        };
        let seen_at = moment(&self.appears_at).map_or(now, |appears_at| appears_at.max(now));
        let day = french::relative_day(time.date(), seen_at.date());
        format!("{day} à {}", french::time(time.time()))
    }

    pub fn date(&self) -> &str {
        &self.date
    }

    pub fn time(&self) -> &str {
        &self.time
    }

    pub fn appears_at(&self) -> &str {
        &self.appears_at
    }

    pub fn disappears_at(&self) -> &str {
        &self.disappears_at
    }

    pub fn set_date(&mut self, date: String) {
        self.date = date;
        self.follow_event_time();
    }

    pub fn set_time(&mut self, time: String) {
        self.time = time;
        self.follow_event_time();
    }

    pub fn set_appears_at(&mut self, moment: String) {
        self.appears_at = moment;
        self.period = PeriodChoice::Chosen;
    }

    pub fn set_disappears_at(&mut self, moment: String) {
        self.disappears_at = moment;
        self.period = PeriodChoice::Chosen;
    }

    /// The event, or what is wrong with the fields, for the user.
    pub fn draft(&self) -> Result<EventDraft, String> {
        let text = EventText::try_new(&self.text).map_err(|error| match error {
            EventTextError::Empty => "Écrivez le message.".to_owned(),
            EventTextError::TooLong => {
                format!(
                    "Le message dépasse {} caractères.",
                    EventText::MAX_CHARACTERS
                )
            }
        })?;
        let time = self
            .event_time()
            .ok_or("Indiquez le jour et l’heure de l’événement.")?;
        Ok(EventDraft {
            text,
            time,
            display: self.period()?,
        })
    }

    /// When the message is on screen, or what is wrong with it, for the user.
    pub fn period(&self) -> Result<DisplayPeriod, String> {
        let appears_at = moment(&self.appears_at).ok_or("Indiquez quand le message apparaît.")?;
        let disappears_at =
            moment(&self.disappears_at).ok_or("Indiquez quand le message disparaît.")?;
        DisplayPeriod::try_new(appears_at, disappears_at)
            .map_err(|_| "Le message doit disparaître après être apparu.".to_owned())
    }

    fn event_time(&self) -> Option<NaiveDateTime> {
        let date = NaiveDate::parse_from_str(&self.date, DATE).ok()?;
        Some(date.and_time(NaiveTime::parse_from_str(&self.time, TIME).ok()?))
    }

    fn follow_event_time(&mut self) {
        if let (PeriodChoice::Automatic, Some(time)) = (self.period, self.event_time()) {
            self.appears_at = (time - SHOWN_BEFORE).format(MOMENT).to_string();
            self.disappears_at = (time + SHOWN_AFTER).format(MOMENT).to_string();
        }
    }
}

fn moment(text: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(text, MOMENT).ok()
}

/// When a message shows, seen from `now`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Now,
    Later,
    Over,
}

impl Phase {
    pub fn at(now: NaiveDateTime, display: DisplayPeriod) -> Self {
        if display.contains(now) {
            Self::Now
        } else if now < display.appears_at() {
            Self::Later
        } else {
            Self::Over
        }
    }
}

/// Says when the message will be on screen once saved.
pub fn display_sentence(now: NaiveDateTime, display: DisplayPeriod) -> String {
    let start = french::moment(display.appears_at(), now.date());
    let end = french::moment(display.disappears_at(), display.appears_at().date());
    match Phase::at(now, display) {
        Phase::Now => {
            let end = french::moment(display.disappears_at(), now.date());
            format!("S’affichera tout de suite, jusqu’à {end}.")
        }
        Phase::Later => format!("S’affichera à partir de : {start}, jusqu’à {end}."),
        Phase::Over => "Cette période est passée : le message ne s’affichera pas.".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(hour: u32, minute: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 22)
            .unwrap()
            .and_hms_opt(hour, minute, 0)
            .unwrap()
    }

    #[test]
    fn the_period_follows_the_event_until_it_is_chosen() {
        let mut fields = EventFields::new(at(13, 20));
        assert_eq!(fields.time(), "14:00");
        fields.set_time("15:00".to_owned());
        assert_eq!(fields.appears_at(), "2026-12-22T12:00");
        assert_eq!(fields.disappears_at(), "2026-12-22T17:00");

        fields.set_appears_at("2026-12-22T09:00".to_owned());
        fields.set_time("16:00".to_owned());
        assert_eq!(fields.appears_at(), "2026-12-22T09:00");
        assert_eq!(fields.disappears_at(), "2026-12-22T17:00");
    }

    #[test]
    fn the_heading_is_the_one_seen_when_the_message_appears() {
        let mut fields = EventFields::new(at(13, 20));
        assert_eq!(fields.heading(at(13, 20)), "Aujourd’hui à 14\u{a0}h");
        fields.set_date("2026-12-25".to_owned());
        assert_eq!(fields.heading(at(13, 20)), "Aujourd’hui à 14\u{a0}h");
        fields.set_appears_at("2026-12-24T09:00".to_owned());
        assert_eq!(fields.heading(at(13, 20)), "Demain, vendredi à 14\u{a0}h");
        fields.set_time(String::new());
        assert_eq!(fields.heading(at(13, 20)), "Quel jour, à quelle heure ?");
    }

    #[test]
    fn a_draft_goes_through_the_fields_unchanged() {
        let mut fields = EventFields::new(at(13, 20));
        assert!(fields.draft().is_err(), "the text is empty");
        fields.text = "Bonjour".to_owned();
        let draft = fields.draft().unwrap();
        assert_eq!(EventFields::from_draft(&draft).draft().unwrap(), draft);

        fields.set_disappears_at("2026-12-22T01:00".to_owned());
        assert!(fields.draft().is_err(), "it disappears before it appears");
    }

    #[test]
    fn the_sentence_says_when_it_shows() {
        let display = DisplayPeriod::try_new(at(12, 0), at(17, 0)).unwrap();
        assert_eq!(
            display_sentence(at(14, 5), display),
            "S’affichera tout de suite, jusqu’à 17\u{a0}h."
        );
        assert_eq!(
            display_sentence(at(9, 0), display),
            "S’affichera à partir de : 12\u{a0}h, jusqu’à 17\u{a0}h."
        );
        assert_eq!(Phase::at(at(17, 0), display), Phase::Over);
    }
}
