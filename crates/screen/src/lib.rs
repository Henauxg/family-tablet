//! The tablet's screen, which the tablet shows and the family's back-end previews.

pub mod browser_language;
mod call;
mod call_screen;
mod clock_face;
mod contact;
mod contact_bar;
mod day_part;
mod home_screen;
pub mod local_time;
mod message_panel;
mod night_screen;
pub mod sample;
mod schedule;
mod tablet_screen;
pub mod texts;

pub use call::Call;
pub use contact::{Contact, Face};
pub use day_part::DayPart;
pub use message_panel::MessagePanel;
pub use schedule::Schedule;
pub use tablet_screen::{STYLE, TabletScreen};
pub use texts::{PairingTexts, ScreenTexts};
