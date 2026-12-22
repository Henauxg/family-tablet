//! The addresses the server answers at.

use crate::calls::CallId;
use crate::contact::{ContactId, FaceVersion};
use crate::photo::PhotoId;

pub const TABLET_PAGE: &str = "/tablette";
pub const SESSION: &str = "/api/session";
pub const EVENTS: &str = "/api/events";
pub const CONTACTS: &str = "/api/contacts";
pub const PHOTOS: &str = "/api/photos";
pub const SETTINGS: &str = "/api/settings";
pub const TABLETS: &str = "/api/tablets";
pub const PAIRING_CODE: &str = "/api/tablets/code";
pub const LIVE_SOCKET: &str = "/api/live";
/// The calls that ring for the member.
pub const CALLS: &str = "/api/calls";
pub const TABLET_CALLS: &str = "/api/tablet/calls";
pub const MEMBERS: &str = "/api/members";
pub const PHONE_SERVICE: &str = "/api/phone-service";
/// Twilio asks here which number to dial.
pub const CALL_WEBHOOK: &str = "/api/twilio/voice";
/// The parameter, passed on by Twilio, that names whom the tablet calls.
pub const CALLED_CONTACT: &str = "contact";
pub const CALL_TOKEN: &str = "/api/tablet/call-token";
pub const PAIRING: &str = "/api/tablet/pairing";
pub const TABLET_STATE: &str = "/api/tablet/state";
pub const TABLET_SOCKET: &str = "/api/tablet/socket";

pub fn photo_image(id: PhotoId) -> String {
    format!("{PHOTOS}/{}/image", id.get())
}

pub fn contact_face(id: ContactId, version: FaceVersion) -> String {
    format!("{CONTACTS}/{}/face?v={}", id.get(), version.get())
}

pub fn call(id: CallId) -> String {
    format!("{CALLS}/{}", id.get())
}

pub fn tablet_call(contact: ContactId) -> String {
    format!("{TABLET_CALLS}/{}", contact.get())
}
