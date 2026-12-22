use chrono::{NaiveDateTime, NaiveTime, TimeDelta, Timelike};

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

    /// `moment`, or the end of the night it falls in. The night screen shows no message.
    pub fn after_night(moment: NaiveDateTime) -> NaiveDateTime {
        match Self::at(moment.time()) {
            Self::Morning | Self::Afternoon | Self::Evening => moment,
            Self::Night => next(MORNING_START, moment),
        }
    }

    /// The start of the first night after `moment`.
    pub fn next_night(moment: NaiveDateTime) -> NaiveDateTime {
        next(NIGHT_START, moment)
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

/// The first time after `moment` that it is `hour` o'clock.
fn next(hour: u32, moment: NaiveDateTime) -> NaiveDateTime {
    let same_day = moment.date().and_time(NaiveTime::MIN) + TimeDelta::hours(i64::from(hour));
    if moment < same_day {
        same_day
    } else {
        same_day + TimeDelta::days(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn moment(day: u32, hour: u32, minute: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, day)
            .unwrap()
            .and_hms_opt(hour, minute, 0)
            .unwrap()
    }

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

    #[test]
    fn the_night_ends_in_the_morning() {
        assert_eq!(DayPart::after_night(moment(22, 21, 59)), moment(22, 21, 59));
        assert_eq!(DayPart::after_night(moment(22, 22, 0)), moment(23, 7, 0));
        assert_eq!(DayPart::after_night(moment(23, 6, 59)), moment(23, 7, 0));
        assert_eq!(DayPart::next_night(moment(22, 21, 59)), moment(22, 22, 0));
        assert_eq!(DayPart::next_night(moment(22, 22, 0)), moment(23, 22, 0));
    }
}
