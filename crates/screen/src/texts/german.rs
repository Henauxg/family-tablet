//! The tablet's texts in German, and how German writes dates and times.

use jiff::civil::{Date, DateTime, Time, Weekday};

use crate::day_part::DayPart;
use crate::texts;
use crate::texts::screen_texts::{CallTexts, PairingTexts, SampleTexts, ScreenTexts};

pub(super) static TEXTS: ScreenTexts = ScreenTexts {
    part_of_day: |part| match part {
        DayPart::Morning => "Es ist Vormittag",
        DayPart::Afternoon => "Es ist Nachmittag",
        DayPart::Evening => "Es ist Abend",
        DayPart::Night => "Es ist Nacht",
    },
    date: weekday_and_day,
    relative_day,
    unbroken,
    message_from: |author| format!("Nachricht von {author}"),
    call: CallTexts {
        start: "Anrufen",
        ringing: |name| format!("Ich rufe {name} an …"),
        ringing_detail: |name| format!("{name} geht gleich ran."),
        answered: |name| format!("{name} ist dran"),
        answered_detail: "Einen Moment …",
        talking: |name| format!("Du sprichst mit {name}"),
        talk_time: |minutes| match minutes {
            0 => "Ihr telefoniert gerade".to_owned(),
            1 => "Ihr telefoniert seit 1 Minute".to_owned(),
            _ => format!("Ihr telefoniert seit {minutes} Minuten"),
        },
        unanswered: |name| format!("{name} geht nicht ran"),
        failed: "Der Anruf hat nicht geklappt",
        try_later: "Du kannst es etwas später noch mal versuchen.",
        sees_you: |name| format!("{name} sieht dich"),
        cancel: "Abbrechen",
        hang_up: "Auflegen",
        back: "Zurück",
    },
    pairing: PairingTexts {
        connecting: "Verbindung wird hergestellt …",
        title: "Dieses Tablet verbinden",
        code: "Code von der Website der Familie",
        connect: "Verbinden",
        unreachable: "Der Server antwortet nicht. Prüfen Sie das WLAN.",
        too_many_attempts: "Zu viele Versuche. Fordern Sie einen neuen Code an.",
        wrong_code: "Dieser Code ist falsch oder abgelaufen.",
    },
    sample: SampleTexts {
        sea: "Urlaub am Meer",
        chalet: "Die Berghütte",
        garden: "Dein Garten",
        birthday: "Maries Geburtstag",
        visit: "Marie besucht dich um 15 Uhr. Wir backen Kuchen und essen dann zusammen zu Abend.",
        call: "Marie ruft dich um 10 Uhr an",
        shopping: "Marie bringt dir um 16 Uhr die Einkäufe",
        dinner: "Abendessen bei Marie. Wir holen dich ab.",
    },
};

pub fn weekday(date: Date) -> &'static str {
    match date.weekday() {
        Weekday::Monday => "Montag",
        Weekday::Tuesday => "Dienstag",
        Weekday::Wednesday => "Mittwoch",
        Weekday::Thursday => "Donnerstag",
        Weekday::Friday => "Freitag",
        Weekday::Saturday => "Samstag",
        Weekday::Sunday => "Sonntag",
    }
}

/// A weekday for a small place, such as `Mi.`.
pub fn short_weekday(date: Date) -> String {
    let letters: String = weekday(date).chars().take(2).collect();
    format!("{letters}.")
}

/// The day and the month, such as `22. Dezember`.
pub fn day_and_month(date: Date) -> String {
    let month = match date.month() {
        1 => "Januar",
        2 => "Februar",
        3 => "März",
        4 => "April",
        5 => "Mai",
        6 => "Juni",
        7 => "Juli",
        8 => "August",
        9 => "September",
        10 => "Oktober",
        11 => "November",
        _ => "Dezember",
    };
    format!("{}.\u{a0}{month}", date.day())
}

/// The weekday, the day and the month, such as `Dienstag, 22. Dezember`.
pub fn weekday_and_day(date: Date) -> String {
    format!("{}, {}", weekday(date), day_and_month(date))
}

/// A time as it is written, such as `15 Uhr` or `15:30 Uhr`.
pub fn time(time: Time) -> String {
    match (time.hour(), time.minute()) {
        (hour, 0) => format!("{hour}\u{a0}Uhr"),
        (hour, minute) => format!("{hour}:{minute:02}\u{a0}Uhr"),
    }
}

/// The name of a day as seen from `today`, such as `Morgen, Mittwoch`.
pub fn relative_day(date: Date, today: Date) -> String {
    match (date - today).get_days() {
        0 => "Heute".to_owned(),
        1 => format!("Morgen, {}", weekday(date)),
        2..=6 => weekday(date).to_owned(),
        _ => weekday_and_day(date),
    }
}

/// A moment as seen from `today`, after a word such as `bis`: `17 Uhr`, or
/// `Mittwoch, 23. Dezember, 10 Uhr`.
pub fn moment(moment: DateTime, today: Date) -> String {
    let (date, time) = (moment.date(), time(moment.time()));
    if date == today {
        time
    } else {
        format!("{}, {time}", weekday_and_day(date))
    }
}

/// A moment that is over, as seen from `today`, such as `gestern um 17 Uhr`, or
/// `am Mittwoch, 23. Dezember, um 10 Uhr`.
pub fn past_moment(moment: DateTime, today: Date) -> String {
    let (date, time) = (moment.date(), time(moment.time()));
    if date == today {
        format!("heute um {time}")
    } else if date.tomorrow().ok() == Some(today) {
        format!("gestern um {time}")
    } else {
        format!("am {}, um {time}", weekday_and_day(date))
    }
}

/// `text` with the space of `15 Uhr` made unbreakable.
pub fn unbroken(text: &str) -> String {
    texts::unbroken(text, |word, next| texts::is_quantity(word, next, &["Uhr"]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil;

    #[test]
    fn dates_read_in_german() {
        let today = civil::date(2026, 12, 22);
        assert_eq!(short_weekday(today), "Di.");
        assert_eq!(relative_day(today, today), "Heute");
        let day = |day| relative_day(civil::date(2026, 12, day), today);
        assert_eq!(day(23), "Morgen, Mittwoch");
        assert_eq!(day(24), "Donnerstag");
        assert_eq!(day(29), "Dienstag, 29.\u{a0}Dezember");
    }

    #[test]
    fn times_read_in_german() {
        let at = |hour, minute| time(civil::time(hour, minute, 0, 0));
        assert_eq!(at(15, 0), "15\u{a0}Uhr");
        assert_eq!(at(9, 5), "9:05\u{a0}Uhr");
        assert_eq!(unbroken("Um 15 Uhr."), "Um 15\u{a0}Uhr.");
    }

    #[test]
    fn a_moment_names_its_day_unless_it_is_today() {
        let today = civil::date(2026, 12, 22);
        let other = civil::date(2026, 12, 23).at(10, 0, 0, 0);
        assert_eq!(moment(today.at(17, 0, 0, 0), today), "17\u{a0}Uhr");
        assert_eq!(
            moment(other, today),
            "Mittwoch, 23.\u{a0}Dezember, 10\u{a0}Uhr"
        );
        let past = civil::date(2026, 12, 20).at(18, 5, 0, 0);
        assert_eq!(
            past_moment(past, today),
            "am Sonntag, 20.\u{a0}Dezember, um 18:05\u{a0}Uhr"
        );
    }
}
