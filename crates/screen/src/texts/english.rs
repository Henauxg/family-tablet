//! The tablet's texts in English, and how English writes dates and times.

use jiff::civil::{Date, DateTime, Time, Weekday};

use crate::day_part::DayPart;
use crate::texts;
use crate::texts::screen_texts::{CallTexts, PairingTexts, SampleTexts, ScreenTexts};

pub(super) static TEXTS: ScreenTexts = ScreenTexts {
    part_of_day: |part| match part {
        DayPart::Morning => "It’s morning",
        DayPart::Afternoon => "It’s afternoon",
        DayPart::Evening => "It’s evening",
        DayPart::Night => "It’s night-time",
    },
    date: weekday_and_day,
    relative_day,
    unbroken,
    message_from: |author| format!("Message from {author}"),
    call: CallTexts {
        start: "Call",
        ringing: |name| format!("Calling {name}…"),
        ringing_detail: |name| format!("{name} will answer soon."),
        answered: |name| format!("{name} has answered"),
        answered_detail: "One moment…",
        talking: |name| format!("You’re talking to {name}"),
        talk_time: |minutes| match minutes {
            0 => "The call has just started".to_owned(),
            1 => "You’ve been talking for 1 minute".to_owned(),
            _ => format!("You’ve been talking for {minutes} minutes"),
        },
        unanswered: |name| format!("{name} isn’t answering"),
        failed: "The call didn’t work",
        try_later: "You can try again a little later.",
        sees_you: |name| format!("{name} can see you"),
        cancel: "Cancel",
        hang_up: "Hang up",
        back: "Back",
    },
    pairing: PairingTexts {
        connecting: "Connecting…",
        title: "Connect this tablet",
        code: "Code shown in Family Desk",
        connect: "Connect",
        unreachable: "The server isn’t responding. Check the Wi-Fi.",
        too_many_attempts: "Too many attempts. Ask for a new code.",
        wrong_code: "This code is wrong, or it has expired.",
    },
    sample: SampleTexts {
        sea: "A holiday by the sea",
        chalet: "The chalet",
        garden: "Your garden",
        birthday: "Marie’s birthday",
        visit: "Marie is coming to see you at 3 pm. We’ll bake a cake, then have dinner together.",
        call: "Marie will call you at 10 am",
        shopping: "Marie is bringing your shopping at 4 pm",
        dinner: "Dinner at Marie’s. We’ll come and pick you up.",
    },
};

pub fn weekday(date: Date) -> &'static str {
    match date.weekday() {
        Weekday::Monday => "Monday",
        Weekday::Tuesday => "Tuesday",
        Weekday::Wednesday => "Wednesday",
        Weekday::Thursday => "Thursday",
        Weekday::Friday => "Friday",
        Weekday::Saturday => "Saturday",
        Weekday::Sunday => "Sunday",
    }
}

/// A weekday for a small place, such as `Wed`.
pub fn short_weekday(date: Date) -> String {
    weekday(date).chars().take(3).collect()
}

/// The day and the month, such as `22 December`.
pub fn day_and_month(date: Date) -> String {
    let month = match date.month() {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        _ => "December",
    };
    format!("{} {month}", date.day())
}

/// The weekday, the day and the month, such as `Tuesday 22 December`.
pub fn weekday_and_day(date: Date) -> String {
    format!("{} {}", weekday(date), day_and_month(date))
}

/// A time as it is spoken, such as `3 pm`, `3:30 pm` or `midday`. `12 am` says better than
/// `midnight` that the day starts then.
pub fn time(time: Time) -> String {
    let half = if time.hour() < 12 { "am" } else { "pm" };
    let hour = match time.hour() % 12 {
        0 => 12,
        hour => hour,
    };
    match (time.hour(), time.minute()) {
        (12, 0) => "midday".to_owned(),
        (_, 0) => format!("{hour}\u{a0}{half}"),
        (_, minute) => format!("{hour}:{minute:02}\u{a0}{half}"),
    }
}

/// The name of a day as seen from `today`, such as `Tomorrow, Wednesday`.
pub fn relative_day(date: Date, today: Date) -> String {
    match (date - today).get_days() {
        0 => "Today".to_owned(),
        1 => format!("Tomorrow, {}", weekday(date)),
        2..=6 => weekday(date).to_owned(),
        _ => weekday_and_day(date),
    }
}

/// A moment as seen from `today`, such as `5 pm`, or `Wednesday 23 December at 10 am`.
pub fn moment(moment: DateTime, today: Date) -> String {
    let (date, time) = (moment.date(), time(moment.time()));
    if date == today {
        time
    } else {
        format!("{} at {time}", weekday_and_day(date))
    }
}

/// A moment that is over, as seen from `today`, such as `yesterday at 5 pm`, or
/// `on Wednesday 23 December at 10 am`.
pub fn past_moment(moment: DateTime, today: Date) -> String {
    let (date, time) = (moment.date(), time(moment.time()));
    if date == today {
        format!("today at {time}")
    } else if date.tomorrow().ok() == Some(today) {
        format!("yesterday at {time}")
    } else {
        format!("on {} at {time}", weekday_and_day(date))
    }
}

/// `text` with the space of `3 pm` made unbreakable.
pub fn unbroken(text: &str) -> String {
    texts::unbroken(text, |word, next| {
        texts::is_quantity(word, next, &["am", "pm"])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil;

    #[test]
    fn dates_read_in_english() {
        let today = civil::date(2026, 12, 22);
        assert_eq!(short_weekday(today), "Tue");
        assert_eq!(relative_day(today, today), "Today");
        let day = |day| relative_day(civil::date(2026, 12, day), today);
        assert_eq!(day(23), "Tomorrow, Wednesday");
        assert_eq!(day(24), "Thursday");
        assert_eq!(day(29), "Tuesday 29 December");
    }

    #[test]
    fn times_read_in_english() {
        let at = |hour, minute| time(civil::time(hour, minute, 0, 0));
        assert_eq!(at(0, 0), "12\u{a0}am");
        assert_eq!(at(0, 15), "12:15\u{a0}am");
        assert_eq!(at(9, 5), "9:05\u{a0}am");
        assert_eq!(at(12, 0), "midday");
        assert_eq!(at(12, 30), "12:30\u{a0}pm");
        assert_eq!(at(15, 0), "3\u{a0}pm");
        assert_eq!(
            unbroken("Come at 3 pm, Marie."),
            "Come at 3\u{a0}pm, Marie."
        );
    }

    #[test]
    fn a_moment_names_its_day_unless_it_is_today() {
        let today = civil::date(2026, 12, 22);
        let other = civil::date(2026, 12, 23).at(10, 0, 0, 0);
        assert_eq!(moment(today.at(17, 0, 0, 0), today), "5\u{a0}pm");
        assert_eq!(moment(other, today), "Wednesday 23 December at 10\u{a0}am");
        let past = civil::date(2026, 12, 21).at(18, 5, 0, 0);
        assert_eq!(past_moment(past, today), "yesterday at 6:05\u{a0}pm");
    }
}
