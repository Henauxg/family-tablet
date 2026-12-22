//! The addresses the server answers at.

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
pub const CALL_SERVICE: &str = "/api/calls";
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
