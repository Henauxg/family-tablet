use family_tablet_screen::DayPart;
use jiff::civil::DateTime;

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

    pub fn end(self, appears_at: DateTime) -> DateTime {
        use jiff::ToSpan;

        match self {
            Self::EndOfDay => DayPart::next_night(appears_at),
            Self::OneHour => appears_at.saturating_add(1.hour()),
            Self::ThreeHours => appears_at.saturating_add(3.hours()),
            Self::OneDay => appears_at.saturating_add(1.day()),
            Self::ThreeDays => appears_at.saturating_add(3.days()),
            Self::OneWeek => appears_at.saturating_add(1.week()),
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
