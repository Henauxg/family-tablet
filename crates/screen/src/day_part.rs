use chrono::{NaiveTime, Timelike};

const MORNING_START: u32 = 7;
const AFTERNOON_START: u32 = 12;
const EVENING_START: u32 = 18;
const NIGHT_START: u32 = 22;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayPart {
    Morning,
    Afternoon,
    Evening,
    Night,
}

impl DayPart {
    pub fn at(time: NaiveTime) -> Self {
        match time.hour() {
            MORNING_START..AFTERNOON_START => Self::Morning,
            AFTERNOON_START..EVENING_START => Self::Afternoon,
            EVENING_START..NIGHT_START => Self::Evening,
            _ => Self::Night,
        }
    }

    pub fn sentence(self) -> &'static str {
        match self {
            Self::Morning => "C’est le matin",
            Self::Afternoon => "C’est l’après-midi",
            Self::Evening => "C’est le soir",
            Self::Night => "C’est la nuit",
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::Morning => "morning",
            Self::Afternoon => "afternoon",
            Self::Evening => "evening",
            Self::Night => "night",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(hour: u32, minute: u32) -> DayPart {
        DayPart::at(NaiveTime::from_hms_opt(hour, minute, 0).unwrap())
    }

    #[test]
    fn parts_change_on_the_hour() {
        assert_eq!(at(6, 59), DayPart::Night);
        assert_eq!(at(7, 0), DayPart::Morning);
        assert_eq!(at(12, 0), DayPart::Afternoon);
        assert_eq!(at(18, 0), DayPart::Evening);
        assert_eq!(at(21, 59), DayPart::Evening);
        assert_eq!(at(22, 0), DayPart::Night);
        assert_eq!(at(0, 0), DayPart::Night);
    }
}
