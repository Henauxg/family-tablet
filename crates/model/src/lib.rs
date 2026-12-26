//! What the server, the tablet and the family's back-end say to each other.

mod access;
mod app_version;
mod call_route;
mod calls;
mod contact;
mod event;
mod face_frame;
mod invitation;
mod language;
mod password;
mod past_call;
pub mod paths;
mod phone;
mod photo;
mod report;
mod settings;
mod tablet;

pub use access::{Credentials, Member, MemberId, PairingCode};
pub use app_version::{AppVersion, AppVersionError};
pub use call_route::{AddressKind, CallRoute, RouteReport, RouteTransport};
pub use calls::{CallCamera, CallId, CallMessage, CallSignal, CallUpdate, IceServer, IncomingCall};
pub use contact::{
    Contact, ContactCard, ContactDraft, ContactId, ContactName, ContactNameError, FaceVersion,
    MAX_CONTACTS,
};
pub use event::{
    DisplayPeriod, DisplayPeriodError, Event, EventDraft, EventId, EventText, EventTextError,
};
pub use face_frame::{FaceFrame, FaceFrameError};
pub use invitation::{
    Invitation, InvitationAnswer, InvitationCode, InvitedContact, SignInCode, Welcome,
};
pub use language::Language;
pub use password::{NewPassword, NewPasswordError, PasswordRule};
pub use past_call::{CallEnding, PastCall};
pub use phone::{FamilyPhone, FirebaseOptions, PhoneApp, PhoneId, PhoneRegistration};
pub use photo::{Caption, CaptionTooLong, Photo, PhotoId};
pub use report::{CallPhase, CallReport, LiveTablet, TabletReport, TabletStatus};
pub use settings::{
    NightCalls, PhotoInterval, PhotoIntervalError, SettingsChange, TabletHangUp, TabletLanguage,
    TabletSettings,
};
pub use tablet::{Tablet, TabletId, TabletName, TabletNameError, TabletState, TabletUpdate};
