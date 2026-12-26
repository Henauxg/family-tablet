//! The tablet's texts in Spanish, and how Spanish writes dates and times.

use jiff::civil::{Date, DateTime, Time, Weekday};

use crate::day_part::DayPart;
use crate::texts::capitalized;
use crate::texts::screen_texts::{CallTexts, PairingTexts, SampleTexts, ScreenTexts};

pub(super) static TEXTS: ScreenTexts = ScreenTexts {
    part_of_day: |part| match part {
        DayPart::Morning => "Es por la mañana",
        DayPart::Afternoon => "Es por la tarde",
        DayPart::Evening => "Es por la tarde",
        DayPart::Night => "Es de noche",
    },
    date: weekday_and_day,
    relative_day,
    unbroken: str::to_owned,
    message_from: |author| format!("Mensaje de {author}"),
    call: CallTexts {
        start: "Llamar a",
        ringing: |name| format!("Llamando a {name}…"),
        ringing_detail: |name| format!("{name} contestará enseguida."),
        answered: |name| format!("{name} ha contestado"),
        answered_detail: "Un momento…",
        talking: |name| format!("Estás hablando con {name}"),
        talk_time: |minutes| match minutes {
            0 => "Llamada en curso".to_owned(),
            1 => "Lleváis 1 minuto hablando".to_owned(),
            _ => format!("Lleváis {minutes} minutos hablando"),
        },
        unanswered: |name| format!("{name} no contesta"),
        failed: "No se ha podido llamar",
        try_later: "Puedes volver a llamar dentro de un rato.",
        sees_you: |name| format!("{name} te está viendo"),
        cancel: "Cancelar",
        hang_up: "Colgar",
        back: "Volver",
    },
    pairing: PairingTexts {
        connecting: "Conectando…",
        title: "Conectar esta tablet",
        code: "Código que aparece en la página de la familia",
        connect: "Conectar",
        unreachable: "El servidor no responde. Comprueba el wifi.",
        too_many_attempts: "Demasiados intentos. Pide un código nuevo.",
        wrong_code: "Este código no es válido o ha caducado.",
    },
    sample: SampleTexts {
        sea: "Vacaciones en la playa",
        chalet: "La casa de la montaña",
        garden: "Tu jardín",
        birthday: "Cumpleaños de Marie",
        visit: "Marie viene a verte a las 15:00. Haremos un bizcocho y luego cenaremos juntos.",
        call: "Marie te llama a las 10:00",
        shopping: "Marie te trae la compra a las 16:00",
        dinner: "Cena en casa de Marie. Pasaremos a buscarte.",
    },
};

pub fn weekday(date: Date) -> &'static str {
    match date.weekday() {
        Weekday::Monday => "lunes",
        Weekday::Tuesday => "martes",
        Weekday::Wednesday => "miércoles",
        Weekday::Thursday => "jueves",
        Weekday::Friday => "viernes",
        Weekday::Saturday => "sábado",
        Weekday::Sunday => "domingo",
    }
}

/// A weekday for a small place, such as `mié.`.
pub fn short_weekday(date: Date) -> String {
    let letters: String = weekday(date).chars().take(3).collect();
    format!("{letters}.")
}

/// The day and the month, such as `22 de diciembre`.
pub fn day_and_month(date: Date) -> String {
    let month = match date.month() {
        1 => "enero",
        2 => "febrero",
        3 => "marzo",
        4 => "abril",
        5 => "mayo",
        6 => "junio",
        7 => "julio",
        8 => "agosto",
        9 => "septiembre",
        10 => "octubre",
        11 => "noviembre",
        _ => "diciembre",
    };
    format!("{} de {month}", date.day())
}

/// The weekday, the day and the month, such as `martes 22 de diciembre`.
pub fn weekday_and_day(date: Date) -> String {
    format!("{} {}", weekday(date), day_and_month(date))
}

/// A time with its article, such as `las 15:30` or `la 1:00`.
pub fn time(time: Time) -> String {
    let article = if time.hour() == 1 { "la" } else { "las" };
    format!("{article} {}:{:02}", time.hour(), time.minute())
}

/// The name of a day as seen from `today`, such as `Mañana, miércoles`.
pub fn relative_day(date: Date, today: Date) -> String {
    match (date - today).get_days() {
        0 => "Hoy".to_owned(),
        1 => format!("Mañana, {}", weekday(date)),
        2..=6 => capitalized(weekday(date)),
        _ => capitalized(&weekday_and_day(date)),
    }
}

/// A moment as seen from `today`, after a word such as `hasta`: `las 17:00`, or
/// `el miércoles 23 de diciembre a las 10:00`.
pub fn moment(moment: DateTime, today: Date) -> String {
    let (date, time) = (moment.date(), time(moment.time()));
    if date == today {
        time
    } else {
        format!("el {} a {time}", weekday_and_day(date))
    }
}

/// A moment that is over, as seen from `today`, such as `ayer a las 17:00`.
pub fn past_moment(moment: DateTime, today: Date) -> String {
    let (date, time) = (moment.date(), time(moment.time()));
    if date == today {
        format!("hoy a {time}")
    } else if date.tomorrow().ok() == Some(today) {
        format!("ayer a {time}")
    } else {
        format!("el {} a {time}", weekday_and_day(date))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil;

    #[test]
    fn dates_read_in_spanish() {
        let today = civil::date(2026, 12, 22);
        assert_eq!(short_weekday(civil::date(2026, 12, 23)), "mié.");
        assert_eq!(relative_day(today, today), "Hoy");
        let day = |day| relative_day(civil::date(2026, 12, day), today);
        assert_eq!(day(23), "Mañana, miércoles");
        assert_eq!(day(24), "Jueves");
        assert_eq!(day(29), "Martes 29 de diciembre");
    }

    #[test]
    fn a_moment_has_its_articles() {
        let today = civil::date(2026, 12, 22);
        let other = civil::date(2026, 12, 23);
        assert_eq!(moment(today.at(17, 0, 0, 0), today), "las 17:00");
        assert_eq!(moment(today.at(1, 5, 0, 0), today), "la 1:05");
        assert_eq!(
            moment(other.at(10, 0, 0, 0), today),
            "el miércoles 23 de diciembre a las 10:00"
        );
        assert_eq!(
            past_moment(today.at(18, 5, 0, 0), other),
            "ayer a las 18:05"
        );
    }
}
