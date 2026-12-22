//! Dates and times in French words.

use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime, Timelike, Weekday};

pub fn weekday(date: NaiveDate) -> &'static str {
    match date.weekday() {
        Weekday::Mon => "lundi",
        Weekday::Tue => "mardi",
        Weekday::Wed => "mercredi",
        Weekday::Thu => "jeudi",
        Weekday::Fri => "vendredi",
        Weekday::Sat => "samedi",
        Weekday::Sun => "dimanche",
    }
}

/// A weekday for a small place, such as `mer.`.
pub fn short_weekday(date: NaiveDate) -> String {
    let letters: String = weekday(date).chars().take(3).collect();
    format!("{letters}.")
}

/// The day and the month, such as `22 décembre`, or `1er mai`.
pub fn day_and_month(date: NaiveDate) -> String {
    let month = match date.month() {
        1 => "janvier",
        2 => "février",
        3 => "mars",
        4 => "avril",
        5 => "mai",
        6 => "juin",
        7 => "juillet",
        8 => "août",
        9 => "septembre",
        10 => "octobre",
        11 => "novembre",
        _ => "décembre",
    };
    match date.day() {
        1 => format!("1er {month}"),
        day => format!("{day} {month}"),
    }
}

/// A time as it is spoken, such as `15 h` or `15 h 30`.
pub fn time(time: NaiveTime) -> String {
    match (time.hour(), time.minute()) {
        (hour, 0) => format!("{hour}\u{a0}h"),
        (hour, minute) => format!("{hour}\u{a0}h\u{a0}{minute:02}"),
    }
}

/// The name of a day as seen from `today`, such as `Demain, mercredi`.
pub fn relative_day(date: NaiveDate, today: NaiveDate) -> String {
    let weekday = weekday(date);
    match (date - today).num_days() {
        0 => "Aujourd’hui".to_owned(),
        1 => format!("Demain, {weekday}"),
        2..=6 => capitalized(weekday),
        _ => format!("{} {}", capitalized(weekday), day_and_month(date)),
    }
}

/// A moment as seen from `today`, such as `17 h`, or `mercredi 23 décembre à 10 h`.
pub fn moment(moment: NaiveDateTime, today: NaiveDate) -> String {
    let (date, time) = (moment.date(), time(moment.time()));
    if date == today {
        time
    } else {
        format!("{} {} à {time}", weekday(date), day_and_month(date))
    }
}

/// `text` with the spaces of `15 h` and `Bonjour !` made unbreakable, so no line starts with the rest.
pub fn unbroken(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut words = text.split(' ').peekable();
    while let Some(word) = words.next() {
        result.push_str(word);
        if let Some(next) = words.peek() {
            let is_hour = word.ends_with(|letter: char| letter.is_ascii_digit())
                && next.trim_end_matches(['.', ',', '!', '?']) == "h";
            let is_minute = word == "h" && next.starts_with(|letter: char| letter.is_ascii_digit());
            let is_mark = next.starts_with(['!', '?', ':', ';', '»']) || word.ends_with('«');
            result.push(if is_hour || is_minute || is_mark {
                '\u{a0}'
            } else {
                ' '
            });
        }
    }
    result
}

fn capitalized(word: &str) -> String {
    let mut letters = word.chars();
    match letters.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), letters.as_str()),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn times_and_marks_stay_on_one_line() {
        assert_eq!(
            unbroken("Marie passe à 15 h 30, puis à 18 h. À ce soir !"),
            "Marie passe à 15\u{a0}h\u{a0}30, puis à 18\u{a0}h. À ce soir\u{a0}!"
        );
        assert_eq!(unbroken("Il a 3 huîtres"), "Il a 3 huîtres");
    }

    #[test]
    fn dates_read_in_french() {
        assert_eq!(weekday(date(2026, 12, 22)), "mardi");
        assert_eq!(short_weekday(date(2026, 12, 23)), "mer.");
        assert_eq!(day_and_month(date(2026, 12, 22)), "22 décembre");
        assert_eq!(day_and_month(date(2027, 5, 1)), "1er mai");
    }

    #[test]
    fn times_read_in_french() {
        assert_eq!(
            time(NaiveTime::from_hms_opt(15, 0, 0).unwrap()),
            "15\u{a0}h"
        );
        assert_eq!(
            time(NaiveTime::from_hms_opt(9, 5, 0).unwrap()),
            "9\u{a0}h\u{a0}05"
        );
    }

    #[test]
    fn a_moment_names_its_day_unless_it_is_today() {
        let today = date(2026, 12, 22);
        assert_eq!(
            moment(today.and_hms_opt(17, 0, 0).unwrap(), today),
            "17\u{a0}h"
        );
        let tomorrow = date(2026, 12, 23).and_hms_opt(10, 30, 0).unwrap();
        assert_eq!(
            moment(tomorrow, today),
            "mercredi 23 décembre à 10\u{a0}h\u{a0}30"
        );
    }

    #[test]
    fn days_are_named_from_today() {
        let today = date(2026, 12, 22);
        assert_eq!(relative_day(today, today), "Aujourd’hui");
        assert_eq!(relative_day(date(2026, 12, 23), today), "Demain, mercredi");
        assert_eq!(relative_day(date(2026, 12, 24), today), "Jeudi");
        assert_eq!(relative_day(date(2026, 12, 29), today), "Mardi 29 décembre");
    }
}
