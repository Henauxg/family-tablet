use family_tablet_model::ContactId;
use gloo_timers::future::TimeoutFuture;

use crate::phone;

const SIMULATED_RINGING_MILLISECONDS: u32 = 7_000;

/// What carries the tablet's calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Phone,
    /// Nobody is called. The demo pretends.
    Simulated(Answer),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
}

/// How a call ended, when nobody hung up on the tablet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    HungUp,
    Unanswered,
    Failed,
}

impl Line {
    /// Calls until the other side ends it. Dropping the future hangs up.
    pub async fn call(self, contact: ContactId, on_answer: impl FnOnce()) -> Ending {
        match self {
            Self::Phone => phone::call(contact, on_answer).await,
            Self::Simulated(answer) => {
                TimeoutFuture::new(SIMULATED_RINGING_MILLISECONDS).await;
                match answer {
                    Answer::Yes => {
                        on_answer();
                        std::future::pending().await
                    }
                    Answer::No => Ending::Unanswered,
                }
            }
        }
    }
}
