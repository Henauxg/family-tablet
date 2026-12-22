//! Made-up data, for the demo and the tests.

use chrono::{NaiveDate, NaiveTime, TimeDelta};
use dioxus::prelude::*;
use family_tablet_model::{
    Caption, ContactCard, ContactId, ContactName, DisplayPeriod, Event, EventDraft, EventId,
    EventText, Photo, PhotoId, TabletState,
};

use crate::contact::Contact;
use crate::schedule::{Schedule, ScreenPhoto};

const NAME: &str = "Marie";

/// A whole screen of made-up data.
pub fn schedule(today: NaiveDate) -> Schedule {
    let photos = [
        photo(1, asset!("/assets/photo_sea.svg"), "Vacances à la mer"),
        photo(2, asset!("/assets/photo_chalet.svg"), "Le chalet"),
        photo(3, asset!("/assets/photo_garden.svg"), "Ton jardin"),
        photo(4, asset!("/assets/photo_cake.svg"), "Anniversaire de Marie"),
    ];
    let state = TabletState {
        events: events(today),
        ..TabletState::default()
    };
    Schedule {
        contacts: contacts(),
        photos: photos.into_iter().flatten().collect(),
        ..Schedule::from_state(state)
    }
}

pub fn contacts() -> Vec<Contact> {
    let card = ContactName::try_new(NAME).ok().map(|name| ContactCard {
        id: ContactId::new(1),
        name,
        face: None,
    });
    let image = asset!("/assets/face_marie.svg").to_string();
    let contact = card.map(|card| Contact {
        card,
        image: Some(image),
    });
    contact.into_iter().collect()
}

pub fn events(today: NaiveDate) -> Vec<Event> {
    let events = [
        event(
            today,
            0,
            15,
            "Marie vient te voir à 15 h. On prendra une douche, puis on dînera ensemble.",
        ),
        event(today, 1, 10, "L’infirmière passe à 10 h"),
        event(today, 1, 16, "Marie t’apporte les courses à 16 h"),
        event(today, 2, 18, "Dîner chez Marie. On vient te chercher."),
    ];
    events.into_iter().flatten().collect()
}

/// An event shown from three hours before it to two hours after.
fn event(today: NaiveDate, days: i64, hour: i64, text: &str) -> Option<Event> {
    let time = today.and_time(NaiveTime::MIN) + TimeDelta::days(days) + TimeDelta::hours(hour);
    let display =
        DisplayPeriod::try_new(time - TimeDelta::hours(3), time + TimeDelta::hours(2)).ok()?;
    let text = EventText::try_new(text).ok()?;
    Some(Event {
        id: EventId::new(0),
        author: NAME.to_owned(),
        draft: EventDraft {
            text,
            day: time.date(),
            display,
        },
    })
}

fn photo(id: u32, image: Asset, caption: &str) -> Option<ScreenPhoto> {
    let photo = Photo {
        id: PhotoId::new(id),
        caption: Caption::try_new(caption).ok()?,
    };
    Some(ScreenPhoto {
        photo,
        image: image.to_string(),
    })
}
