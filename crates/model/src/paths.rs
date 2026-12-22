//! The addresses the server answers at.

use crate::photo::PhotoId;

pub const TABLET_PAGE: &str = "/tablette";
pub const SESSION: &str = "/api/session";
pub const EVENTS: &str = "/api/events";
pub const PHOTOS: &str = "/api/photos";
pub const SETTINGS: &str = "/api/settings";
pub const TABLETS: &str = "/api/tablets";
pub const PAIRING_CODE: &str = "/api/tablets/code";
pub const LIVE_SOCKET: &str = "/api/live";
pub const PAIRING: &str = "/api/tablet/pairing";
pub const TABLET_STATE: &str = "/api/tablet/state";
pub const TABLET_SOCKET: &str = "/api/tablet/socket";

pub fn photo_image(id: PhotoId) -> String {
    format!("{PHOTOS}/{}/image", id.get())
}
