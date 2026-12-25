use family_tablet_call::{CallError, CallEvent, Ending, LocalMedia};
use family_tablet_model::ContactId;
use gloo_timers::future::TimeoutFuture;
use wasm_bindgen::JsValue;

const SIMULATED_RINGING_MILLISECONDS: u32 = 7_000;
const SIMULATED_CONNECTION_MILLISECONDS: u32 = 2_000;
const SIMULATED_TALK_MILLISECONDS: u32 = 90_000;

/// What carries the tablet's calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Family,
    /// Nobody is called. The demo pretends.
    Simulated(Answer),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
}

impl Line {
    /// Calls until the other side ends it. Dropping the future hangs up.
    pub async fn call(self, contact: ContactId, on_event: impl FnMut(CallEvent)) -> Ending {
        match self {
            Self::Family => call_family(contact, on_event)
                .await
                .unwrap_or_else(|error| {
                    web_sys::console::warn_1(&JsValue::from_str(&format!(
                        "the call failed: {error}"
                    )));
                    Ending::Failed
                }),
            Self::Simulated(answer) => simulate(answer, on_event).await,
        }
    }
}

async fn call_family(
    contact: ContactId,
    on_event: impl FnMut(CallEvent),
) -> Result<Ending, CallError> {
    let microphone = LocalMedia::microphone().await?;
    family_tablet_call::place(contact, microphone, on_event).await
}

async fn simulate(answer: Answer, mut on_event: impl FnMut(CallEvent)) -> Ending {
    TimeoutFuture::new(SIMULATED_RINGING_MILLISECONDS).await;
    match answer {
        Answer::Yes => {
            on_event(CallEvent::Answered);
            TimeoutFuture::new(SIMULATED_CONNECTION_MILLISECONDS).await;
            on_event(CallEvent::Connected);
            TimeoutFuture::new(SIMULATED_TALK_MILLISECONDS).await;
            Ending::HungUp
        }
        Answer::No => Ending::Unanswered,
    }
}
