use std::pin::pin;
use std::time::Duration;

use family_tablet_link::{Link, LinkClosed};
use family_tablet_model::{CallCamera, CallId, CallSignal, CallUpdate, ContactId, paths};
use futures_util::StreamExt;
use futures_util::future::{self, Either};
use futures_util::stream::{self, Stream};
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
    /// The two sides hear each other.
    Connected,
    /// Where the tablet's camera shows, once it is on.
    Picture(Picture),
    /// How the tablet's camera now is. It stays off when the tablet does not allow it.
    Camera(CallCamera),
}

/// How a call ended, when this side did not hang up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    HungUp,
    Unanswered,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Tablet,
    Family,
}

enum Step {
    Update(Result<Option<CallUpdate>, LinkClosed>),
    Peer(PeerEvent),
    CameraRequest(CallCamera),
}

/// Calls a contact from the tablet. Dropping the future hangs up.
pub async fn place(
    contact: ContactId,
    microphone: LocalMedia,
    on_event: impl FnMut(CallEvent),
) -> Result<Ending, CallError> {
    let path = paths::tablet_call(contact);
    talk(&path, Side::Tablet, microphone, stream::pending(), on_event).await
}

/// Answers a call from the tablet, and passes on what `camera_requests` asks of its camera.
/// Dropping the future hangs up.
pub async fn answer(
    call: CallId,
    microphone: LocalMedia,
    camera_requests: impl Stream<Item = CallCamera> + Unpin,
    on_event: impl FnMut(CallEvent),
) -> Result<Ending, CallError> {
    let path = paths::call(call);
    talk(&path, Side::Family, microphone, camera_requests, on_event).await
}

async fn talk(
    path: &str,
    side: Side,
    microphone: LocalMedia,
    camera_requests: impl Stream<Item = CallCamera> + Unpin,
    mut on_event: impl FnMut(CallEvent),
) -> Result<Ending, CallError> {
    let mut link = Link::open(path, MAX_SILENCE)?;
    let servers = loop {
        match link.receive(CHECK_MILLISECONDS).await? {
            Some(CallUpdate::Answered(servers)) => break servers,
            Some(CallUpdate::Unanswered) => return Ok(Ending::Unanswered),
            Some(CallUpdate::NoContact) => return Ok(Ending::Failed),
            Some(CallUpdate::Heartbeat | CallUpdate::Signal(_)) | None => {}
        }
    };

    let (mut peer, events) = Peer::open(microphone, &servers)?;
    if side == Side::Tablet {
        link.send(&CallSignal::Offer(peer.offer().await?)).await?;
    }
    let mut steps = stream::select(
        events.map(Step::Peer),
        camera_requests.map(Step::CameraRequest),
    );
    let start = Instant::now();
    let mut is_connected = false;
    loop {
        let step = {
            let update = pin!(link.receive(CHECK_MILLISECONDS));
            match future::select(update, steps.next()).await {
                Either::Left((update, _)) => Step::Update(update),
                Either::Right((Some(step), _)) => step,
                Either::Right((None, _)) => Step::Peer(PeerEvent::Broken),
            }
        };
        match step {
            Step::Update(Ok(Some(CallUpdate::Signal(signal)))) => match signal {
                CallSignal::Offer(offer) => {
                    let answer = peer.answer(&offer).await?;
                    link.send(&CallSignal::Answer(answer)).await?;
                }
                CallSignal::Answer(answer) => peer.take_answer(&answer).await?,
                CallSignal::Candidate(candidate) => peer.add_candidate(&candidate).await?,
                CallSignal::Camera(camera) => {
                    let camera = match side {
                        Side::Family => camera,
                        Side::Tablet => {
                            let camera = peer.turn_camera(camera).await?;
                            link.send(&CallSignal::Camera(camera)).await?;
                            camera
                        }
                    };
                    on_event(CallEvent::Camera(camera));
                }
            },
            Step::Update(Ok(_)) => {}
            Step::Update(Err(LinkClosed)) | Step::Peer(PeerEvent::Broken) => {
                return Ok(if is_connected {
                    Ending::HungUp
                } else {
                    Ending::Failed
                });
            }
            Step::Peer(PeerEvent::Candidate(candidate)) => {
                link.send(&CallSignal::Candidate(candidate)).await?;
            }
            Step::Peer(PeerEvent::Connected) => {
                // It comes again after a short cut.
                if !is_connected {
                    is_connected = true;
                    on_event(CallEvent::Connected);
                }
            }
            Step::Peer(PeerEvent::Track(track)) => {
                let stream = MediaStream::new()?;
                stream.add_track(&track);
                if track.kind() == "video" {
                    on_event(CallEvent::Picture(Picture(stream)));
                } else {
                    peer.play(&stream)?;
                }
            }
            Step::CameraRequest(camera) => link.send(&CallSignal::Camera(camera)).await?,
        }
        if !is_connected && start.elapsed() > MAX_CONNECTION_TIME {
            return Ok(Ending::Failed);
        }
    }
}
