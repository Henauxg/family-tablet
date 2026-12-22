use family_tablet_model::{CallCamera, IceServer, RouteReport};
use futures_channel::mpsc::{self, UnboundedReceiver};
use js_sys::{Array, JSON, Object};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    HtmlAudioElement, MediaStream, MediaStreamTrack, RtcConfiguration, RtcIceServer,
    RtcPeerConnection, RtcPeerConnectionIceEvent, RtcPeerConnectionState, RtcRtpSender,
    RtcRtpTransceiverDirection, RtcRtpTransceiverInit, RtcSdpType, RtcSessionDescriptionInit,
    RtcTrackEvent,
};

use crate::call_error::CallError;
use crate::local_media::LocalMedia;
use crate::route;

pub enum PeerEvent {
    /// A way to reach this side.
    Candidate(String),
    Connected,
    Broken,
    /// The other side's microphone or camera.
    Track(MediaStreamTrack),
}

/// This side of the direct connection. It closes when it goes.
pub struct Peer {
    connection: RtcPeerConnection,
    sound: Option<HtmlAudioElement>,
    _microphone: LocalMedia,
    /// Where the tablet sends its picture. The camera can then turn on and off during the call.
    picture_sender: Option<RtcRtpSender>,
    camera: Option<LocalMedia>,
    _on_candidate: Closure<dyn FnMut(RtcPeerConnectionIceEvent)>,
    _on_state: Closure<dyn FnMut()>,
    _on_track: Closure<dyn FnMut(RtcTrackEvent)>,
}

impl Peer {
    /// Sends `microphone` to the other side until the call ends. `servers` help to reach it.
    pub fn open(
        microphone: LocalMedia,
        servers: &[IceServer],
    ) -> Result<(Self, UnboundedReceiver<PeerEvent>), CallError> {
        let configuration = RtcConfiguration::new();
        let servers: Array = servers.iter().map(browser_server).collect();
        configuration.set_ice_servers(&servers);
        let connection = RtcPeerConnection::new_with_configuration(&configuration)?;
        for track in microphone.tracks() {
            connection.add_track_0(&track, microphone.stream());
        }
        let (sender, events) = mpsc::unbounded();

        // Sending fails only once the call is over.
        let candidates = sender.clone();
        let on_candidate = Closure::new(move |event: RtcPeerConnectionIceEvent| {
            let candidate = event.candidate().map(|candidate| candidate.to_json());
            let text = candidate.and_then(|candidate| JSON::stringify(&candidate).ok());
            if let Some(text) = text {
                let _ = candidates.unbounded_send(PeerEvent::Candidate(text.into()));
            }
        });
        let (states, observed) = (sender.clone(), connection.clone());
        let on_state = Closure::new(move || {
            let event = match observed.connection_state() {
                RtcPeerConnectionState::Connected => PeerEvent::Connected,
                RtcPeerConnectionState::Failed => PeerEvent::Broken,
                // A lost connection may come back by itself.
                _ => return,
            };
            let _ = states.unbounded_send(event);
        });
        let on_track = Closure::new(move |event: RtcTrackEvent| {
            let _ = sender.unbounded_send(PeerEvent::Track(event.track()));
        });
        connection.set_onicecandidate(Some(on_candidate.as_ref().unchecked_ref()));
        connection.set_onconnectionstatechange(Some(on_state.as_ref().unchecked_ref()));
        connection.set_ontrack(Some(on_track.as_ref().unchecked_ref()));
        let peer = Self {
            connection,
            sound: None,
            _microphone: microphone,
            picture_sender: None,
            camera: None,
            _on_candidate: on_candidate,
            _on_state: on_state,
            _on_track: on_track,
        };
        Ok((peer, events))
    }

    /// How the other side can connect to this one, which may later send a picture.
    pub async fn offer(&mut self) -> Result<String, CallError> {
        let sends = RtcRtpTransceiverInit::new();
        sends.set_direction(RtcRtpTransceiverDirection::Sendonly);
        let picture = self
            .connection
            .add_transceiver_with_str_and_init("video", &sends);
        self.picture_sender = Some(picture.sender());
        let offer = JsFuture::from(self.connection.create_offer()).await?;
        self.describe_this_side(offer).await
    }

    pub async fn answer(&self, offer: &str) -> Result<String, CallError> {
        self.describe_other_side(RtcSdpType::Offer, offer).await?;
        let answer = JsFuture::from(self.connection.create_answer()).await?;
        self.describe_this_side(answer).await
    }

    pub async fn take_answer(&self, answer: &str) -> Result<(), CallError> {
        self.describe_other_side(RtcSdpType::Answer, answer).await
    }

    pub async fn add_candidate(&self, text: &str) -> Result<(), CallError> {
        let candidate = JSON::parse(text)?;
        let candidate = Some(candidate.unchecked_ref());
        let addition = self
            .connection
            .add_ice_candidate_with_opt_rtc_ice_candidate_init(candidate);
        JsFuture::from(addition).await?;
        Ok(())
    }

    /// Turns this side's camera on or off, and returns how it now is.
    pub async fn turn_camera(&mut self, wanted: CallCamera) -> Result<CallCamera, CallError> {
        let Some(sender) = &self.picture_sender else {
            return Ok(CallCamera::Off);
        };
        match (wanted, &self.camera) {
            (CallCamera::On, Some(_)) => Ok(CallCamera::On),
            (CallCamera::On, None) => {
                let Some(camera) = LocalMedia::allowed_camera().await else {
                    return Ok(CallCamera::Off);
                };
                JsFuture::from(sender.replace_track(camera.tracks().next().as_ref())).await?;
                self.camera = Some(camera);
                Ok(CallCamera::On)
            }
            (CallCamera::Off, _) => {
                JsFuture::from(sender.replace_track(None)).await?;
                self.camera = None;
                Ok(CallCamera::Off)
            }
        }
    }

    /// Which way the call takes now. The call goes on when the browser does not say it.
    pub async fn route(&self) -> RouteReport {
        let is_connected = self.connection.connection_state() == RtcPeerConnectionState::Connected;
        let statistics = self.statistics().await.unwrap_or_default();
        route::read(&statistics, is_connected)
    }

    async fn statistics(&self) -> Result<String, CallError> {
        let statistics = JsFuture::from(self.connection.get_stats()).await?;
        let entries = Object::from_entries(&statistics)?;
        Ok(JSON::stringify(&entries)?.into())
    }

    pub fn play(&mut self, sound: &MediaStream) -> Result<(), CallError> {
        let element = HtmlAudioElement::new()?;
        element.set_autoplay(true);
        element.set_src_object(Some(sound));
        self.sound = Some(element);
        Ok(())
    }

    async fn describe_this_side(&self, description: JsValue) -> Result<String, CallError> {
        let description: RtcSessionDescriptionInit = description.unchecked_into();
        JsFuture::from(self.connection.set_local_description(&description)).await?;
        Ok(description.get_sdp().unwrap_or_default())
    }

    async fn describe_other_side(&self, kind: RtcSdpType, text: &str) -> Result<(), CallError> {
        let description = RtcSessionDescriptionInit::new(kind);
        description.set_sdp(text);
        JsFuture::from(self.connection.set_remote_description(&description)).await?;
        Ok(())
    }
}

fn browser_server(server: &IceServer) -> RtcIceServer {
    let result = RtcIceServer::new();
    let urls: Array = server
        .urls
        .iter()
        .map(|url| JsValue::from_str(url))
        .collect();
    result.set_urls(&urls);
    if let (Some(username), Some(credential)) = (&server.username, &server.credential) {
        result.set_username(username);
        result.set_credential(credential);
    }
    result
}

impl Drop for Peer {
    fn drop(&mut self) {
        // The browser must not call listeners that are gone.
        self.connection.set_onicecandidate(None);
        self.connection.set_onconnectionstatechange(None);
        self.connection.set_ontrack(None);
        self.connection.close();
        if let Some(sound) = &self.sound {
            sound.set_src_object(None);
        }
    }
}
