use family_tablet_model::CallSignal;
use futures_channel::mpsc::{self, UnboundedReceiver};
use js_sys::JSON;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    HtmlAudioElement, MediaStream, MediaStreamTrack, RtcPeerConnection, RtcPeerConnectionIceEvent,
    RtcPeerConnectionState, RtcSdpType, RtcSessionDescriptionInit, RtcTrackEvent,
};

use crate::call_error::CallError;
use crate::local_media::LocalMedia;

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
    media: Vec<LocalMedia>,
    _on_candidate: Closure<dyn FnMut(RtcPeerConnectionIceEvent)>,
    _on_state: Closure<dyn FnMut()>,
    _on_track: Closure<dyn FnMut(RtcTrackEvent)>,
}

impl Peer {
    pub fn open() -> Result<(Self, UnboundedReceiver<PeerEvent>), CallError> {
        let connection = RtcPeerConnection::new()?;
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
            media: Vec::new(),
            _on_candidate: on_candidate,
            _on_state: on_state,
            _on_track: on_track,
        };
        Ok((peer, events))
    }

    /// Sends a microphone or a camera to the other side, until the call ends.
    pub fn share(&mut self, media: LocalMedia) {
        for track in media.tracks() {
            self.connection.add_track_0(&track, media.stream());
        }
        self.media.push(media);
    }

    pub async fn offer(&self) -> Result<CallSignal, CallError> {
        let offer = JsFuture::from(self.connection.create_offer()).await?;
        self.describe_this_side(offer).await.map(CallSignal::Offer)
    }

    /// Takes in what the other side says, and returns the reply if there is one.
    pub async fn hear(&self, signal: CallSignal) -> Result<Option<CallSignal>, CallError> {
        match signal {
            CallSignal::Offer(text) => {
                self.describe_other_side(RtcSdpType::Offer, &text).await?;
                let answer = JsFuture::from(self.connection.create_answer()).await?;
                let answer = self.describe_this_side(answer).await?;
                Ok(Some(CallSignal::Answer(answer)))
            }
            CallSignal::Answer(text) => {
                self.describe_other_side(RtcSdpType::Answer, &text).await?;
                Ok(None)
            }
            CallSignal::Candidate(text) => {
                let candidate = JSON::parse(&text)?;
                let candidate = Some(candidate.unchecked_ref());
                let addition = self
                    .connection
                    .add_ice_candidate_with_opt_rtc_ice_candidate_init(candidate);
                JsFuture::from(addition).await?;
                Ok(None)
            }
        }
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
