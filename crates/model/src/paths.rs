//! The addresses the server answers at.

use crate::calls::CallId;
use crate::contact::{ContactId, FaceVersion};
use crate::face_frame::FaceFrame;
use crate::photo::PhotoId;

pub const TABLET_PAGE: &str = "/tablette";
/// The code of the invitation comes after a `#`.
pub const INVITATION_PAGE: &str = "/invitation";
pub const SESSION: &str = "/api/session";
/// Gives a member a code that opens the Android app.
pub const SIGN_IN_CODE: &str = "/api/session/code";
/// Where the Android app gives this code.
pub const SIGN_IN_WITH_CODE: &str = "/api/session/from-code";
pub const INVITATION: &str = "/api/invitation";
pub const INVITATION_PASSWORD: &str = "/api/invitation/password";
pub const EVENTS: &str = "/api/events";
pub const CONTACTS: &str = "/api/contacts";
pub const PHOTOS: &str = "/api/photos";
pub const SETTINGS: &str = "/api/settings";
pub const TABLETS: &str = "/api/tablets";
pub const PAIRING_CODE: &str = "/api/tablets/code";
pub const LIVE_SOCKET: &str = "/api/live";
/// The calls that ring for the member.
pub const CALLS: &str = "/api/calls";
/// The calls that are over.
pub const PAST_CALLS: &str = "/api/past-calls";
pub const TABLET_CALLS: &str = "/api/tablet/calls";
pub const MEMBERS: &str = "/api/members";
/// The family's Android app.
pub const PHONES: &str = "/api/phones";
/// The phones that ring, for the family to see.
pub const PHONE_LIST: &str = "/api/phones/list";
pub const TEST_RING: &str = "/api/phones/test-ring";
/// Which version of the Android app the server has, and its file.
pub const PHONE_APP: &str = "/api/phone-app";
pub const PHONE_APP_FILE: &str = "/api/phone-app/file";
/// The same file for someone who installs the app: it knows the server, and who asked for it.
pub const PHONE_APP_INSTALLER: &str = "/api/phone-app/installer";
pub const PAIRING: &str = "/api/tablet/pairing";
pub const TABLET_STATE: &str = "/api/tablet/state";
pub const TABLET_SOCKET: &str = "/api/tablet/socket";

pub fn photo_image(id: PhotoId) -> String {
    format!("{PHOTOS}/{}/image", id.get())
}

pub fn contact_face(id: ContactId, version: FaceVersion) -> String {
    format!("{CONTACTS}/{}/face?v={}", id.get(), version.get())
}

/// The whole photo that the face comes from.
pub fn contact_photo(id: ContactId, version: FaceVersion) -> String {
    format!("{CONTACTS}/{}/photo?v={}", id.get(), version.get())
}

/// Takes a new photo, whose face shows this part of it.
pub fn new_contact_photo(id: ContactId, frame: FaceFrame) -> String {
    let (left, top, zoom) = (frame.left(), frame.top(), frame.zoom());
    format!(
        "{CONTACTS}/{}/photo?left={left}&top={top}&zoom={zoom}",
        id.get()
    )
}

/// Takes another `FaceFrame` for the photo that the server has.
pub fn contact_frame(id: ContactId) -> String {
    format!("{CONTACTS}/{}/frame", id.get())
}

pub fn call(id: CallId) -> String {
    format!("{CALLS}/{}", id.get())
}

pub fn tablet_call(contact: ContactId) -> String {
    format!("{TABLET_CALLS}/{}", contact.get())
}
