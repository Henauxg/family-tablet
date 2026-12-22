//! What the server, the tablet and the family's back-end say to each other.

mod access;
mod calls;
mod contact;
mod event;
pub mod paths;
mod photo;
mod report;
mod settings;
mod tablet;

pub use access::{Credentials, Member, MemberId, PairingCode};
pub use calls::{
    CallCamera, CallId, CallSignal, CallToken, CallUpdate, IncomingCall, PhoneService,
};
pub use contact::{
    Contact, ContactCard, ContactDraft, ContactId, ContactName, ContactNameError, FaceVersion,
    MAX_CONTACTS, PhoneNumber, PhoneNumberError,
};
pub use event::{
    DisplayPeriod, DisplayPeriodError, Event, EventDraft, EventId, EventText, EventTextError,
};
pub use photo::{Caption, CaptionTooLong, Photo, PhotoId};
pub use report::{CallPhase, CallReport, LiveTablet, TabletReport, TabletStatus};
pub use settings::{NightCalls, PhotoInterval, PhotoIntervalError, TabletSettings};
pub use tablet::{Tablet, TabletId, TabletName, TabletNameError, TabletState, TabletUpdate};
