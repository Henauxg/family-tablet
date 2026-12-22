use family_tablet_call::{CallError, CallEvent, Ending, LocalMedia};
use family_tablet_model::{CallCamera, ContactId};
use gloo_timers::future::TimeoutFuture;
use wasm_bindgen::JsValue;

use crate::phone;

const SIMULATED_RINGING_MILLISECONDS: u32 = 7_000;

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
    pub async fn call(self, contact: ContactId, on_answer: impl FnMut(CallCamera)) -> Ending {
        match self {
            Self::Family => call_family(contact, on_answer)
                .await
                .unwrap_or_else(|error| {
                    web_sys::console::warn_1(&JsValue::from_str(&format!(
                        "the call failed: {error}"
                    )));
                    Ending::Failed
                }),
            Self::Simulated(answer) => simulate(answer, on_answer).await,
        }
    }
}

/// Calls the contact's pages, or their phone when they have no account.
async fn call_family(
    contact: ContactId,
    mut on_answer: impl FnMut(CallCamera),
) -> Result<Ending, CallError> {
    let microphone = LocalMedia::microphone().await?;
    let ending = family_tablet_call::place(contact, microphone, |event| match event {
        CallEvent::Connected(camera) => on_answer(camera),
        // The family sends none.
        CallEvent::Picture(_) => {}
    });
    match ending.await? {
        Ending::UsePhone => Ok(phone::call(contact, || on_answer(CallCamera::Off)).await),
        ending => Ok(ending),
    }
}

async fn simulate(answer: Answer, mut on_answer: impl FnMut(CallCamera)) -> Ending {
    TimeoutFuture::new(SIMULATED_RINGING_MILLISECONDS).await;
    match answer {
        Answer::Yes => {
            on_answer(CallCamera::Off);
            std::future::pending().await
        }
        Answer::No => Ending::Unanswered,
    }
}
