//! The tablet's texts in Italian, and how Italian writes dates and times.

use jiff::civil::{Date, DateTime, Time, Weekday};

use crate::day_part::DayPart;
use crate::texts::capitalized;
use crate::texts::screen_texts::{CallTexts, PairingTexts, SampleTexts, ScreenTexts};

pub(super) static TEXTS: ScreenTexts = ScreenTexts {
    part_of_day: |part| match part {
        DayPart::Morning => "È mattina",
        DayPart::Afternoon => "È pomeriggio",
        DayPart::Evening => "È sera",
        DayPart::Night => "È notte",
    },
    date: weekday_and_day,
    relative_day,
    unbroken: str::to_owned,
    message_from: |author| format!("Messaggio di {author}"),
    call: CallTexts {
        start: "Chiama",
        ringing: |name| format!("Chiamo {name}…"),
        ringing_detail: |name| format!("{name} risponderà tra poco."),
        answered: |name| format!("{name} ha risposto"),
        answered_detail: "Un momento…",
        talking: |name| format!("Stai parlando con {name}"),
        talk_time: |minutes| match minutes {
            0 => "Siete al telefono".to_owned(),
            1 => "Siete al telefono da 1 minuto".to_owned(),
            _ => format!("Siete al telefono da {minutes} minuti"),
        },
        unanswered: |name| format!("{name} non risponde"),
        failed: "La chiamata non funziona",
        try_later: "Puoi riprovare un po’ più tardi.",
        sees_you: |name| format!("{name} ti vede"),
        cancel: "Annulla",
        hang_up: "Riaggancia",
        back: "Indietro",
    },
    pairing: PairingTexts {
        connecting: "Connessione…",
        title: "Collega questo tablet",
        code: "Codice mostrato sul sito della famiglia",
        connect: "Collega",
        unreachable: "Il server non risponde. Controlla il Wi-Fi.",
        too_many_attempts: "Troppi tentativi. Chiedi un nuovo codice.",
        wrong_code: "Questo codice non è valido o è scaduto.",
    },
    sample: SampleTexts {
        sea: "Vacanze al mare",
        chalet: "La baita",
        garden: "Il tuo giardino",
        birthday: "Compleanno di Marie",
        visit: "Marie viene a trovarti alle 15:00. Faremo una torta e poi ceneremo insieme.",
        call: "Marie ti chiama alle 10:00",
        shopping: "Marie ti porta la spesa alle 16:00",
        dinner: "Cena da Marie. Passiamo a prenderti.",
    },
};

pub fn weekday(date: Date) -> &'static str {
    match date.weekday() {
        Weekday::Monday => "lunedì",
        Weekday::Tuesday => "martedì",
        Weekday::Wednesday => "mercoledì",
        Weekday::Thursday => "giovedì",
        Weekday::Friday => "venerdì",
        Weekday::Saturday => "sabato",
        Weekday::Sunday => "domenica",
    }
}

/// A weekday for a small place, such as `mer.`.
pub fn short_weekday(date: Date) -> String {
    let letters: String = weekday(date).chars().take(3).collect();
    format!("{letters}.")
}

/// The day and the month, such as `22 dicembre`, or `1º maggio`.
pub fn day_and_month(date: Date) -> String {
    let month = match date.month() {
        1 => "gennaio",
        2 => "febbraio",
        3 => "marzo",
        4 => "aprile",
        5 => "maggio",
        6 => "giugno",
        7 => "luglio",
        8 => "agosto",
        9 => "settembre",
        10 => "ottobre",
        11 => "novembre",
        _ => "dicembre",
    };
    match date.day() {
        1 => format!("1º {month}"),
        day => format!("{day} {month}"),
    }
}

/// The weekday, the day and the month, such as `martedì 22 dicembre`.
pub fn weekday_and_day(date: Date) -> String {
    format!("{} {}", weekday(date), day_and_month(date))
}

/// The end of a time's article and the time, after `a` or `da`: `lle 15:30`, or `ll’1:00`.
fn article_and_time(time: Time) -> String {
    let (hour, minute) = (time.hour(), time.minute());
    let article = if hour == 1 { "ll’" } else { "lle " };
    format!("{article}{hour}:{minute:02}")
}

/// When something happens, such as `alle 15:30` or `all’1:00`.
pub fn at(time: Time) -> String {
    format!("a{}", article_and_time(time))
}

/// The name of a day as seen from `today`, such as `Domani, mercoledì`.
pub fn relative_day(date: Date, today: Date) -> String {
    match (date - today).get_days() {
        0 => "Oggi".to_owned(),
        1 => format!("Domani, {}", weekday(date)),
        2..=6 => capitalized(weekday(date)),
        _ => capitalized(&weekday_and_day(date)),
    }
}

/// When something ends, as seen from `today`: `fino alle 17:00`, or
/// `fino alle 10:00 di mercoledì 23 dicembre`.
pub fn until(moment: DateTime, today: Date) -> String {
    let (date, at) = (moment.date(), at(moment.time()));
    if date == today {
        format!("fino {at}")
    } else {
        format!("fino {at} di {}", weekday_and_day(date))
    }
}

/// When something starts, as seen from `today`: `dalle 17:00`, or
/// `dalle 10:00 di mercoledì 23 dicembre`.
pub fn from(moment: DateTime, today: Date) -> String {
    let (date, time) = (moment.date(), article_and_time(moment.time()));
    if date == today {
        format!("da{time}")
    } else {
        format!("da{time} di {}", weekday_and_day(date))
    }
}

/// A moment that is over, as seen from `today`, such as `ieri alle 17:00`.
pub fn past_moment(moment: DateTime, today: Date) -> String {
    let (date, at) = (moment.date(), at(moment.time()));
    if date == today {
        format!("oggi {at}")
    } else if date.tomorrow().ok() == Some(today) {
        format!("ieri {at}")
    } else {
        format!("{} {at}", weekday_and_day(date))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil;

    #[test]
    fn dates_read_in_italian() {
        let today = civil::date(2026, 12, 22);
        assert_eq!(short_weekday(today), "mar.");
        assert_eq!(day_and_month(civil::date(2027, 5, 1)), "1º maggio");
        assert_eq!(relative_day(today, today), "Oggi");
        let day = |day| relative_day(civil::date(2026, 12, day), today);
        assert_eq!(day(23), "Domani, mercoledì");
        assert_eq!(day(24), "Giovedì");
        assert_eq!(day(29), "Martedì 29 dicembre");
    }

    #[test]
    fn a_moment_has_its_articles() {
        let today = civil::date(2026, 12, 22);
        let other = civil::date(2026, 12, 23);
        assert_eq!(until(today.at(17, 0, 0, 0), today), "fino alle 17:00");
        assert_eq!(until(today.at(1, 5, 0, 0), today), "fino all’1:05");
        assert_eq!(from(today.at(1, 0, 0, 0), today), "dall’1:00");
        assert_eq!(
            from(other.at(10, 0, 0, 0), today),
            "dalle 10:00 di mercoledì 23 dicembre"
        );
        assert_eq!(past_moment(today.at(18, 5, 0, 0), other), "ieri alle 18:05");
    }
}
