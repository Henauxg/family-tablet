//! Made-up data, for the demo and the tests.

use dioxus::prelude::*;
use family_tablet_model::{
    Caption, ContactCard, ContactId, ContactName, DisplayPeriod, Event, EventDraft, EventId,
    EventText, Language, Photo, PhotoId, TabletState,
};
use jiff::civil::{Date, Time};

use crate::contact::Contact;
use crate::schedule::{Schedule, ScreenPhoto};
use crate::texts::ScreenTexts;

const NAME: &str = "Marie";

/// A whole screen of made-up data.
pub fn schedule(language: Language, today: Date) -> Schedule {
    let texts = &ScreenTexts::of(language).sample;
    let photos = [
        photo(1, asset!("/assets/photo_sea.svg"), texts.sea),
        photo(2, asset!("/assets/photo_chalet.svg"), texts.chalet),
        photo(3, asset!("/assets/photo_garden.svg"), texts.garden),
        photo(4, asset!("/assets/photo_cake.svg"), texts.birthday),
    ];
    let state = TabletState {
        events: events(language, today),
        ..TabletState::default()
    };
    Schedule {
        contacts: contacts(),
        photos: photos.into_iter().flatten().collect(),
        ..Schedule::from_state(state, language)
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

pub fn events(language: Language, today: Date) -> Vec<Event> {
    let texts = &ScreenTexts::of(language).sample;
    let events = [
        event(today, 0, 15, texts.visit),
        event(today, 1, 10, texts.call),
        event(today, 1, 16, texts.shopping),
        event(today, 2, 18, texts.dinner),
    ];
    events.into_iter().flatten().collect()
}

/// An event shown from three hours before it to two hours after.
fn event(today: Date, days: i64, hour: i64, text: &str) -> Option<Event> {
    use jiff::ToSpan;

    let time = today.to_datetime(Time::midnight()) + days.days() + hour.hours();
    let display = DisplayPeriod::try_new(time - 3.hours(), time + 2.hours()).ok()?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil;

    #[test]
    fn the_demo_is_whole_in_every_language() {
        for language in Language::ALL {
            let texts = &ScreenTexts::of(language).sample;
            assert_eq!(events(language, civil::date(2026, 12, 22)).len(), 4);
            for caption in [texts.sea, texts.chalet, texts.garden, texts.birthday] {
                assert!(Caption::try_new(caption).is_ok(), "{caption}");
            }
        }
    }
}
