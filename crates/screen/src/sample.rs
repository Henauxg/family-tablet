//! Made-up data, for the demo and for what the back-end cannot set yet.

use std::time::Duration;

use chrono::{NaiveDate, NaiveTime, TimeDelta};
use dioxus::prelude::*;
use family_tablet_model::{DisplayPeriod, Event, EventDraft, EventId, EventText};

use crate::contact::Contact;
use crate::schedule::{NightCalls, Photo, Schedule};

const AUTHOR: &str = "Marie";

/// A whole screen of made-up data.
pub fn schedule(today: NaiveDate) -> Schedule {
    let events = [
        event(
            today,
            0,
            15,
            "Marie vient te voir. On prendra une douche, puis on dînera ensemble.",
        ),
        event(today, 1, 10, "L’infirmière passe"),
        event(today, 1, 16, "Marie t’apporte les courses"),
        event(today, 2, 18, "Dîner chez Marie. On vient te chercher."),
    ];
    Schedule {
        events: events.into_iter().flatten().collect(),
        ..without_events()
    }
}

/// The contacts and the photos alone.
pub fn without_events() -> Schedule {
    Schedule {
        contacts: vec![Contact {
            name: AUTHOR.to_owned(),
            face: asset!("/assets/face_marie.svg"),
        }],
        events: Vec::new(),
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

/// An event shown from three hours before it to two hours after.
fn event(today: NaiveDate, days: i64, hour: i64, text: &str) -> Option<Event> {
    let time = today.and_time(NaiveTime::MIN) + TimeDelta::days(days) + TimeDelta::hours(hour);
    let display =
        DisplayPeriod::try_new(time - TimeDelta::hours(3), time + TimeDelta::hours(2)).ok()?;
    let text = EventText::try_new(text).ok()?;
    Some(Event {
        id: EventId::new(0),
        author: AUTHOR.to_owned(),
        draft: EventDraft {
            text,
            time,
            display,
        },
    })
}

fn photo(image: Asset, caption: &str) -> Photo {
    Photo {
        image,
        caption: caption.to_owned(),
    }
}
