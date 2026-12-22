use std::pin::pin;
use std::time::Duration;

use family_tablet_link::{Link, LinkClosed};
use family_tablet_model::{CallCamera, CallId, CallSignal, CallUpdate, ContactId, paths};
use futures_util::StreamExt;
use futures_util::future::{self, Either};
use web_sys::MediaStream;
use web_time::Instant;

use crate::call_error::CallError;
use crate::local_media::LocalMedia;
use crate::peer::{Peer, PeerEvent};
use crate::picture::Picture;

/// The server speaks every 5 seconds.
const MAX_SILENCE: Duration = Duration::from_secs(20);
const CHECK_MILLISECONDS: u32 = 1_000;
/// How long the two sides try to reach each other, once the call is answered.
const MAX_CONNECTION_TIME: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, PartialEq)]
pub enum CallEvent {
    /// The two sides hear each other. The camera is the tablet's, as far as this side knows.
    Connected(CallCamera),
    Picture(Picture),
}

/// How a call ended, when this side did not hang up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    HungUp,
    Unanswered,
    /// The contact has only a phone.
    UsePhone,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Tablet,
    Family,
}

/// Calls a contact from the tablet. Dropping the future hangs up.
pub async fn place(
    contact: ContactId,
    microphone: LocalMedia,
    on_event: impl FnMut(CallEvent),
) -> Result<Ending, CallError> {
    let path = paths::tablet_call(contact);
    talk(&path, Side::Tablet, microphone, on_event).await
}

/// Answers a call from the tablet. Dropping the future hangs up.
pub async fn answer(
    call: CallId,
    microphone: LocalMedia,
    on_event: impl FnMut(CallEvent),
) -> Result<Ending, CallError> {
    talk(&paths::call(call), Side::Family, microphone, on_event).await
}

async fn talk(
    path: &str,
    side: Side,
    microphone: LocalMedia,
    mut on_event: impl FnMut(CallEvent),
) -> Result<Ending, CallError> {
    let mut link = Link::open(path, MAX_SILENCE)?;
    let mut camera = loop {
        match link.receive(CHECK_MILLISECONDS).await? {
            Some(CallUpdate::Answered(camera)) => break camera,
            Some(CallUpdate::Unanswered) => return Ok(Ending::Unanswered),
            Some(CallUpdate::UsePhone) => return Ok(Ending::UsePhone),
            Some(CallUpdate::Unreachable) => return Ok(Ending::Failed),
            Some(CallUpdate::Heartbeat | CallUpdate::Signal(_)) | None => {}
        }
    };

    let (mut peer, mut events) = Peer::open()?;
    peer.share(microphone);
    if side == Side::Tablet {
        if camera == CallCamera::On {
            match LocalMedia::allowed_camera().await {
                Some(media) => peer.share(media),
                None => camera = CallCamera::Off,
            }
        }
        link.send(&peer.offer().await?).await?;
    }

    let start = Instant::now();
    let mut is_connected = false;
    loop {
        let step = {
            let update = pin!(link.receive(CHECK_MILLISECONDS));
            match future::select(update, events.next()).await {
                Either::Left((update, _)) => Either::Left(update),
                Either::Right((event, _)) => Either::Right(event),
            }
        };
        match step {
            Either::Left(Ok(Some(CallUpdate::Signal(signal)))) => {
                if let Some(reply) = peer.hear(signal).await? {
                    link.send(&reply).await?;
                }
            }
            Either::Left(Ok(_)) => {}
            Either::Left(Err(LinkClosed)) | Either::Right(Some(PeerEvent::Broken) | None) => {
                return Ok(if is_connected {
                    Ending::HungUp
                } else {
                    Ending::Failed
                });
            }
            Either::Right(Some(PeerEvent::Candidate(candidate))) => {
                link.send(&CallSignal::Candidate(candidate)).await?;
            }
            Either::Right(Some(PeerEvent::Connected)) => {
                // It comes again after a short cut.
                if !is_connected {
                    is_connected = true;
                    on_event(CallEvent::Connected(camera));
                }
            }
            Either::Right(Some(PeerEvent::Track(track))) => {
                let stream = MediaStream::new()?;
                stream.add_track(&track);
                if track.kind() == "video" {
                    on_event(CallEvent::Picture(Picture(stream)));
                } else {
                    peer.play(&stream)?;
                }
            }
        }
        if !is_connected && start.elapsed() > MAX_CONNECTION_TIME {
            return Ok(Ending::Failed);
        }
    }
}
