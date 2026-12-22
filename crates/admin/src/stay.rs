use chrono::{NaiveDateTime, TimeDelta};
use family_tablet_screen::DayPart;

/// How long a message stays on screen once it appears.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stay {
    EndOfDay,
    OneHour,
    ThreeHours,
    OneDay,
    ThreeDays,
    OneWeek,
}

impl Stay {
    pub const ALL: [Self; 6] = [
        Self::EndOfDay,
        Self::OneHour,
        Self::ThreeHours,
        Self::OneDay,
        Self::ThreeDays,
        Self::OneWeek,
    ];

    pub fn end(self, appears_at: NaiveDateTime) -> NaiveDateTime {
        match self {
            Self::EndOfDay => DayPart::next_night(appears_at),
            Self::OneHour => appears_at + TimeDelta::hours(1),
            Self::ThreeHours => appears_at + TimeDelta::hours(3),
            Self::OneDay => appears_at + TimeDelta::days(1),
            Self::ThreeDays => appears_at + TimeDelta::days(3),
            Self::OneWeek => appears_at + TimeDelta::weeks(1),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::EndOfDay => "À la fin de la journée",
            Self::OneHour => "Après 1 heure",
            Self::ThreeHours => "Après 3 heures",
            Self::OneDay => "Après 1 jour",
            Self::ThreeDays => "Après 3 jours",
            Self::OneWeek => "Après 1 semaine",
        }
    }
}
