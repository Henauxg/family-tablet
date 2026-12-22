//! Made-up data, until the server sends the family's.

use std::time::Duration;

use chrono::{Days, NaiveDate, NaiveTime, TimeDelta};
use dioxus::prelude::*;

use crate::contact::Contact;
use crate::schedule::{AgendaEntry, Message, NightCalls, Photo, Schedule};

pub fn schedule(today: NaiveDate) -> Schedule {
    let midnight = today.and_time(NaiveTime::MIN);
    let tomorrow = today + Days::new(1);
    let day_after = today + Days::new(2);
    let marie = Contact {
        name: "Marie".to_owned(),
        face: asset!("/assets/face_marie.svg"),
    };
    Schedule {
        contacts: vec![marie.clone()],
        messages: vec![Message {
            text: "Marie vient te voir. On prendra une douche, puis on dînera ensemble."
                .to_owned(),
            author: marie,
            event_time: midnight + TimeDelta::hours(15),
            appears_at: midnight + TimeDelta::hours(12),
            shown_for: Duration::from_secs(5 * 60 * 60),
        }],
        agenda: vec![
            entry(tomorrow, 10, "L’infirmière passe"),
            entry(tomorrow, 16, "Marie t’apporte les courses"),
            entry(day_after, 18, "Dîner chez Marie. On vient te chercher."),
        ],
        photos: vec![
            photo(asset!("/assets/photo_sea.svg"), "Vacances à la mer"),
            photo(asset!("/assets/photo_chalet.svg"), "Le chalet"),
            photo(asset!("/assets/photo_garden.svg"), "Ton jardin"),
            photo(asset!("/assets/photo_cake.svg"), "Anniversaire de Marie"),
        ],
        photo_interval: Duration::from_secs(20),
        night_calls: NightCalls::Allowed,
    }
}

fn entry(date: NaiveDate, hour: i64, text: &str) -> AgendaEntry {
    AgendaEntry {
        date,
        time: NaiveTime::MIN + TimeDelta::hours(hour),
        text: text.to_owned(),
    }
}

fn photo(image: Asset, caption: &str) -> Photo {
    Photo {
        image,
        caption: caption.to_owned(),
    }
}
