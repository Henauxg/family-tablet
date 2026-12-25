//! Dates and times in French words.

use jiff::civil::{Date, DateTime, Time, Weekday};

pub fn weekday(date: Date) -> &'static str {
    match date.weekday() {
        Weekday::Monday => "lundi",
        Weekday::Tuesday => "mardi",
        Weekday::Wednesday => "mercredi",
        Weekday::Thursday => "jeudi",
        Weekday::Friday => "vendredi",
        Weekday::Saturday => "samedi",
        Weekday::Sunday => "dimanche",
    }
}

/// A weekday for a small place, such as `mer.`.
pub fn short_weekday(date: Date) -> String {
    let letters: String = weekday(date).chars().take(3).collect();
    format!("{letters}.")
}

/// The day and the month, such as `22 décembre`, or `1er mai`.
pub fn day_and_month(date: Date) -> String {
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
pub fn time(time: Time) -> String {
    match (time.hour(), time.minute()) {
        (hour, 0) => format!("{hour}\u{a0}h"),
        (hour, minute) => format!("{hour}\u{a0}h\u{a0}{minute:02}"),
    }
}

/// The name of a day as seen from `today`, such as `Demain, mercredi`.
pub fn relative_day(date: Date, today: Date) -> String {
    let weekday = weekday(date);
    match (date - today).get_days() {
        0 => "Aujourd’hui".to_owned(),
        1 => format!("Demain, {weekday}"),
        2..=6 => capitalized(weekday),
        _ => format!("{} {}", capitalized(weekday), day_and_month(date)),
    }
}

/// A moment as seen from `today`, such as `17 h`, or `mercredi 23 décembre à 10 h`.
pub fn moment(moment: DateTime, today: Date) -> String {
    let (date, time) = (moment.date(), time(moment.time()));
    if date == today {
        time
    } else {
        format!("{} {} à {time}", weekday(date), day_and_month(date))
    }
}

/// A moment that is over, as seen from `today`, such as `hier à 17 h`.
pub fn past_moment(moment: DateTime, today: Date) -> String {
    let (date, time) = (moment.date(), time(moment.time()));
    if date == today {
        format!("aujourd’hui à {time}")
    } else if date.tomorrow().ok() == Some(today) {
        format!("hier à {time}")
    } else {
        format!("{} {} à {time}", weekday(date), day_and_month(date))
    }
}

/// Whose it is, such as `de Paul`, or `d’Anne`. Always `de` before an `h`: the spelling does not
/// tell a silent one.
pub fn of(name: &str) -> String {
    let first = name.chars().flat_map(char::to_lowercase).next();
    if first.is_some_and(|letter| "aàâäeéèêëiîïoôöuùûüœæ".contains(letter)) {
        format!("d’{name}")
    } else {
        format!("de {name}")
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

pub fn capitalized(word: &str) -> String {
    let mut letters = word.chars();
    match letters.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), letters.as_str()),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil;

    fn date(year: i16, month: i8, day: i8) -> Date {
        civil::date(year, month, day)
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
        assert_eq!(time(civil::time(15, 0, 0, 0)), "15\u{a0}h");
        assert_eq!(time(civil::time(9, 5, 0, 0)), "9\u{a0}h\u{a0}05");
    }

    #[test]
    fn a_past_moment_always_names_its_day() {
        let today = date(2027, 1, 1);
        let at = |date: Date| past_moment(date.at(18, 5, 0, 0), today);
        assert_eq!(at(today), "aujourd’hui à 18\u{a0}h\u{a0}05");
        assert_eq!(at(date(2026, 12, 31)), "hier à 18\u{a0}h\u{a0}05");
        assert_eq!(
            at(date(2026, 12, 23)),
            "mercredi 23 décembre à 18\u{a0}h\u{a0}05"
        );
    }

    #[test]
    fn a_name_that_starts_with_a_vowel_loses_the_e_before_it() {
        assert_eq!(of("Paul"), "de Paul");
        assert_eq!(of("Anne"), "d’Anne");
        assert_eq!(of("Élodie"), "d’Élodie");
    }

    #[test]
    fn a_moment_names_its_day_unless_it_is_today() {
        let today = date(2026, 12, 22);
        assert_eq!(moment(today.at(17, 0, 0, 0), today), "17\u{a0}h");
        let tomorrow = date(2026, 12, 23).at(10, 30, 0, 0);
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
