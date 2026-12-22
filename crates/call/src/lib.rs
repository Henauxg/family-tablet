//! A direct call between the tablet's page and a page of the family, with the browser's WebRTC.

mod call_error;
mod direct_call;
mod local_media;
mod peer;
mod picture;
mod route;

pub use call_error::CallError;
pub use direct_call::{CallEvent, Ending, answer, place};
pub use local_media::LocalMedia;
pub use picture::Picture;
