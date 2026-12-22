//! The tablet's screen, which the tablet shows and the family's back-end previews.

mod call;
mod call_screen;
mod clock_face;
mod contact;
mod contact_bar;
mod day_part;
pub mod french;
mod home_screen;
mod night_screen;
pub mod sample;
mod schedule;
mod tablet_screen;

pub use call::{Call, Outcome};
pub use contact::Contact;
pub use schedule::{NightCalls, Photo, Schedule};
pub use tablet_screen::TabletScreen;
