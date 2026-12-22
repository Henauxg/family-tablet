//! What the server, the tablet and the family's back-end say to each other.

mod access;
mod event;
pub mod paths;
mod tablet;

pub use access::{Credentials, Member, PairingCode};
pub use event::{
    DisplayPeriod, DisplayPeriodError, Event, EventDraft, EventId, EventText, EventTextError,
};
pub use tablet::{Tablet, TabletId, TabletState, TabletUpdate};
