use std::pin::pin;
use std::time::Duration;

use family_tablet_link::{Link, LinkClosed};
use family_tablet_model::{
    CallCamera, CallId, CallMessage, CallSignal, CallUpdate, ContactId, RouteReport, paths,
};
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
/// WebRTC may find a better way during the call.
const ROUTE_CHECK_INTERVAL: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, PartialEq)]
pub enum CallEvent {
    Answered,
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

    on_event(CallEvent::Answered);

    let (mut peer, events) = Peer::open(microphone, &servers)?;
    if side == Side::Tablet {
        let offer = CallSignal::Offer(peer.offer().await?);
        link.send(&CallMessage::Signal(offer)).await?;
    }
    let mut steps = stream::select(
        events.map(Step::Peer),
        camera_requests.map(Step::CameraRequest),
    );
    let start = Instant::now();
    let mut is_connected = false;
    let mut last_route = RouteReport::default();
    let mut next_route_check = start;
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
                    let answer = CallSignal::Answer(answer);
                    link.send(&CallMessage::Signal(answer)).await?;
                }
                CallSignal::Answer(answer) => peer.take_answer(&answer).await?,
                CallSignal::Candidate(candidate) => peer.add_candidate(&candidate).await?,
                CallSignal::Camera(camera) => {
                    let camera = match side {
                        Side::Family => camera,
                        Side::Tablet => {
                            let camera = peer.turn_camera(camera).await?;
                            let state = CallSignal::Camera(camera);
                            link.send(&CallMessage::Signal(state)).await?;
                            camera
                        }
                    };
                    on_event(CallEvent::Camera(camera));
                }
            },
            Step::Update(Ok(_)) => {}
            Step::Update(Err(LinkClosed)) if is_connected => return Ok(Ending::HungUp),
            Step::Update(Err(LinkClosed)) => return Ok(Ending::Failed),
            Step::Peer(PeerEvent::Broken) if is_connected => return Ok(Ending::HungUp),
            Step::Peer(PeerEvent::Broken) => break,
            Step::Peer(PeerEvent::Candidate(candidate)) => {
                let candidate = CallSignal::Candidate(candidate);
                link.send(&CallMessage::Signal(candidate)).await?;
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
            Step::CameraRequest(camera) => {
                let request = CallSignal::Camera(camera);
                link.send(&CallMessage::Signal(request)).await?;
            }
        }
        if is_connected && Instant::now() >= next_route_check {
            next_route_check = Instant::now() + ROUTE_CHECK_INTERVAL;
            let route = peer.route().await;
            if route != last_route {
                link.send(&CallMessage::Route(route.clone())).await?;
                last_route = route;
            }
        }
        if !is_connected && start.elapsed() > MAX_CONNECTION_TIME {
            break;
        }
    }
    // The server's log keeps what this side could offer.
    let route = peer.route().await;
    link.send(&CallMessage::Route(route)).await?;
    Ok(Ending::Failed)
}
