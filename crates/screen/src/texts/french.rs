//! The tablet's texts in French, and how French writes dates and times.

use jiff::civil::{Date, DateTime, Time, Weekday};

use crate::day_part::DayPart;
use crate::texts::screen_texts::{CallTexts, PairingTexts, SampleTexts, ScreenTexts};
use crate::texts::{self, capitalized};

pub(super) static TEXTS: ScreenTexts = ScreenTexts {
    part_of_day: |part| match part {
        DayPart::Morning => "C’est le matin",
        DayPart::Afternoon => "C’est l’après-midi",
        DayPart::Evening => "C’est le soir",
        DayPart::Night => "C’est la nuit",
    },
    date: weekday_and_day,
    relative_day,
    unbroken,
    message_from: |author| format!("Message {}", of(author)),
    call: CallTexts {
        start: "Appeler",
        ringing: |name| format!("J’appelle {name}…"),
        ringing_detail: |name| format!("{name} va bientôt répondre."),
        answered: |name| format!("{name} a répondu"),
        answered_detail: "Un instant…",
        talking: |name| format!("Tu parles avec {name}"),
        talk_time: |minutes| match minutes {
            0 => "Appel en cours".to_owned(),
            1 => "Appel en cours, 1 minute".to_owned(),
            _ => format!("Appel en cours, {minutes} minutes"),
        },
        unanswered: |name| format!("{name} ne répond pas"),
        failed: "L’appel ne marche pas",
        try_later: "Tu peux réessayer un peu plus tard.",
        sees_you: |name| format!("{name} te voit"),
        cancel: "Annuler",
        hang_up: "Raccrocher",
        back: "Retour",
    },
    pairing: PairingTexts {
        connecting: "Connexion…",
        title: "Connecter cette tablette",
        code: "Code donné par la page de la famille",
        connect: "Connecter",
        unreachable: "Le serveur ne répond pas. Vérifiez le Wi-Fi.",
        too_many_attempts: "Trop d’essais. Demandez un nouveau code.",
        wrong_code: "Ce code n’est pas valable, ou il a expiré.",
    },
    sample: SampleTexts {
        sea: "Vacances à la mer",
        chalet: "Le chalet",
        garden: "Ton jardin",
        birthday: "Anniversaire de Marie",
        visit: "Marie vient te voir à 15 h. On fera un gâteau, puis on dînera ensemble.",
        call: "Marie t’appelle à 10 h",
        shopping: "Marie t’apporte les courses à 16 h",
        dinner: "Dîner chez Marie. On vient te chercher.",
    },
};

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

/// The weekday, the day and the month, such as `mardi 22 décembre`.
pub fn weekday_and_day(date: Date) -> String {
    format!("{} {}", weekday(date), day_and_month(date))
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
        _ => capitalized(&weekday_and_day(date)),
    }
}

/// When something started, as seen from `today`: `depuis 17 h`, or
/// `depuis le mercredi 23 décembre à 10 h`.
pub fn since(moment: DateTime, today: Date) -> String {
    let (date, time) = (moment.date(), time(moment.time()));
    if date == today {
        format!("depuis {time}")
    } else {
        format!("depuis le {} à {time}", weekday_and_day(date))
    }
}

/// When something starts, as seen from `today`: `à partir de 17 h`, or
/// `à partir du mercredi 23 décembre à 10 h`.
pub fn from(moment: DateTime, today: Date) -> String {
    let (date, time) = (moment.date(), time(moment.time()));
    if date == today {
        format!("à partir de {time}")
    } else {
        format!("à partir du {} à {time}", weekday_and_day(date))
    }
}

/// When something ends, as seen from `today`: `jusqu’à 17 h`, or
/// `jusqu’au mercredi 23 décembre à 10 h`.
pub fn until(moment: DateTime, today: Date) -> String {
    let (date, time) = (moment.date(), time(moment.time()));
    if date == today {
        format!("jusqu’à {time}")
    } else {
        format!("jusqu’au {} à {time}", weekday_and_day(date))
    }
}

/// From a moment until another, as seen from `today`: `de 7 h jusqu’à 9 h`, or
/// `du mardi 22 décembre à 7 h jusqu’au mercredi 23 décembre à 10 h`.
pub fn period(start: DateTime, end: DateTime, today: Date) -> String {
    let (date, time) = (start.date(), time(start.time()));
    let end = until(end, date);
    if date == today {
        format!("de {time} {end}")
    } else {
        format!("du {} à {time} {end}", weekday_and_day(date))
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
        format!("{} à {time}", weekday_and_day(date))
    }
}

/// Whose it is, such as `de Paul`, or `d’Anne`.
pub fn of(name: &str) -> String {
    if starts_with_vowel_sound(name) {
        format!("d’{name}")
    } else {
        format!("de {name}")
    }
}

fn starts_with_vowel_sound(name: &str) -> bool {
    const VOWELS: &str = "aáàâäãåeéèêëiíîïoóôöõuúùûüœæ";
    // The spelling does not tell whether an `h` is silent.
    const SILENT_H: [&str; 29] = [
        "hadrien",
        "harmonie",
        "hector",
        "héléna",
        "helena",
        "hélène",
        "helene",
        "héloïse",
        "heloise",
        "henri",
        "henriette",
        "henry",
        "hermine",
        "hermione",
        "hervé",
        "herve",
        "hilaire",
        "hippolyte",
        "honoré",
        "honore",
        "honorin",
        "honorine",
        "horace",
        "hortense",
        "hubert",
        "hugo",
        "hugues",
        "huguette",
        "hyacinthe",
    ];
    let name = name.to_lowercase();
    let mut letters = name.chars();
    match letters.next() {
        Some('h') => name
            .split(|letter: char| !letter.is_alphabetic())
            .next()
            .is_some_and(|first_name| SILENT_H.contains(&first_name)),
        // `d’Yves`, but `de Yann`.
        Some('y') => letters
            .next()
            .is_some_and(|second| second.is_alphabetic() && !VOWELS.contains(second)),
        Some(first) => VOWELS.contains(first),
        None => false,
    }
}

/// `text` with the spaces of `15 h` and `Bonjour !` made unbreakable, so no line starts with the rest.
pub fn unbroken(text: &str) -> String {
    texts::unbroken(text, |word, next| {
        let is_hour = texts::is_quantity(word, next, &["h"]);
        let is_minute = word == "h" && next.starts_with(|letter: char| letter.is_ascii_digit());
        let is_mark = next.starts_with(['!', '?', ':', ';', '»']) || word.ends_with('«');
        is_hour || is_minute || is_mark
    })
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
        assert_eq!(of("Yves"), "d’Yves");
        assert_eq!(of("Yann"), "de Yann");
        assert_eq!(of("Hélène"), "d’Hélène");
        assert_eq!(of("Henri-Paul"), "d’Henri-Paul");
        assert_eq!(of("Héloïse"), "d’Héloïse");
        assert_eq!(of("Hans"), "de Hans");
        assert_eq!(of("Óscar"), "d’Óscar");
    }

    #[test]
    fn a_moment_has_its_article_unless_it_is_today() {
        let today = date(2026, 12, 22);
        let at_five = today.at(17, 0, 0, 0);
        assert_eq!(since(at_five, today), "depuis 17\u{a0}h");
        assert_eq!(from(at_five, today), "à partir de 17\u{a0}h");
        assert_eq!(until(at_five, today), "jusqu’à 17\u{a0}h");

        let other = date(2026, 12, 23).at(10, 30, 0, 0);
        let day_and_time = "mercredi 23 décembre à 10\u{a0}h\u{a0}30";
        assert_eq!(since(other, today), format!("depuis le {day_and_time}"));
        assert_eq!(from(other, today), format!("à partir du {day_and_time}"));
        assert_eq!(until(other, today), format!("jusqu’au {day_and_time}"));

        let from_five = "de 17\u{a0}h jusqu’au";
        assert_eq!(
            period(at_five, other, today),
            format!("{from_five} {day_and_time}")
        );
        assert_eq!(
            period(other, date(2026, 12, 23).at(12, 0, 0, 0), today),
            format!("du {day_and_time} jusqu’à 12\u{a0}h")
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
