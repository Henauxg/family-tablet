//! The calls from the tablets to the family's pages. The sound and the picture go directly from one
//! page to the other: the server only makes it ring, and passes on what they connect with.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use family_tablet_model::{CallId, CallSignal, IncomingCall, MemberId, TabletId, TabletName};
use tokio::sync::{mpsc, oneshot, watch};

/// More than a page sends before the other one reads.
const WAITING_SIGNALS: usize = 64;

#[derive(Default)]
pub struct Switchboard {
    calls: Mutex<WaitingCalls>,
    changes: watch::Sender<()>,
}

#[derive(Default)]
struct WaitingCalls {
    last_id: u32,
    calls: Vec<WaitingCall>,
}

struct WaitingCall {
    member: MemberId,
    call: IncomingCall,
    /// `None` when the member declines.
    answer: oneshot::Sender<Option<Wire>>,
}

/// One side of an answered call. When it goes, the other side's `receive` returns `None`.
pub struct Wire {
    sender: mpsc::Sender<CallSignal>,
    receiver: mpsc::Receiver<CallSignal>,
}

impl Wire {
    fn pair() -> (Self, Self) {
        let (to_tablet, from_member) = mpsc::channel(WAITING_SIGNALS);
        let (to_member, from_tablet) = mpsc::channel(WAITING_SIGNALS);
        let tablet = Self {
            sender: to_member,
            receiver: from_member,
        };
        let member = Self {
            sender: to_tablet,
            receiver: from_tablet,
        };
        (tablet, member)
    }

    /// Returns `false` when the other side is gone, or reads nothing.
    pub fn send(&self, signal: CallSignal) -> bool {
        self.sender.try_send(signal).is_ok()
    }

    pub async fn receive(&mut self) -> Option<CallSignal> {
        self.receiver.recv().await
    }
}

pub enum Answer {
    Accepted(Wire),
    Declined,
    /// The tablet calls again.
    Replaced,
}

/// A call that waits for an answer. It stops ringing when it goes.
pub struct Ring {
    id: CallId,
    answer: oneshot::Receiver<Option<Wire>>,
    switchboard: Arc<Switchboard>,
}

impl Ring {
    pub fn id(&self) -> CallId {
        self.id
    }

    pub async fn answer(&mut self) -> Answer {
        match (&mut self.answer).await {
            Ok(Some(wire)) => Answer::Accepted(wire),
            Ok(None) => Answer::Declined,
            Err(_) => Answer::Replaced,
        }
    }
}

impl Drop for Ring {
    fn drop(&mut self) {
        self.switchboard.take(|waiting| waiting.call.id == self.id);
    }
}

impl Switchboard {
    /// Rings on every page of `member`. A tablet has one call at a time: an older one stops.
    pub fn ring(
        self: &Arc<Self>,
        member: MemberId,
        tablet: TabletId,
        tablet_name: Option<TabletName>,
    ) -> Ring {
        let (sender, answer) = oneshot::channel();
        let mut waiting = self.lock();
        waiting.calls.retain(|other| other.call.tablet != tablet);
        waiting.last_id = waiting.last_id.wrapping_add(1);
        let id = CallId::new(waiting.last_id);
        waiting.calls.push(WaitingCall {
            member,
            call: IncomingCall {
                id,
                tablet,
                tablet_name,
            },
            answer: sender,
        });
        drop(waiting);
        self.changes.send_replace(());
        Ring {
            id,
            answer,
            switchboard: Arc::clone(self),
        }
    }

    pub fn calls_for(&self, member: MemberId) -> Vec<IncomingCall> {
        let waiting = self.lock();
        let calls = waiting.calls.iter().filter(|call| call.member == member);
        calls.map(|waiting| waiting.call.clone()).collect()
    }

    /// Wakes up when a call starts or stops ringing.
    pub fn changes(&self) -> watch::Receiver<()> {
        self.changes.subscribe()
    }

    /// Joins the member to the tablet, or returns `None` when the call no longer rings.
    pub fn answer(&self, id: CallId, member: MemberId) -> Option<Wire> {
        let waiting = self.take(|waiting| waiting.call.id == id && waiting.member == member)?;
        let (tablet, member) = Wire::pair();
        waiting.answer.send(Some(tablet)).ok()?;
        Some(member)
    }

    /// Returns `false` when the call no longer rings.
    pub fn decline(&self, id: CallId, member: MemberId) -> bool {
        self.take(|waiting| waiting.call.id == id && waiting.member == member)
            .is_some_and(|waiting| waiting.answer.send(None).is_ok())
    }

    fn take(&self, is_wanted: impl Fn(&WaitingCall) -> bool) -> Option<WaitingCall> {
        let mut waiting = self.lock();
        let index = waiting.calls.iter().position(is_wanted)?;
        let taken = waiting.calls.remove(index);
        drop(waiting);
        self.changes.send_replace(());
        Some(taken)
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "any list of calls is valid, and without it no tablet could call until the server restarts"
    )]
    fn lock(&self) -> MutexGuard<'_, WaitingCalls> {
        self.calls.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MARIE: MemberId = MemberId::new(1);
    const PAUL: MemberId = MemberId::new(2);
    const TABLET: TabletId = TabletId::new(1);

    fn only_call(switchboard: &Switchboard) -> CallId {
        switchboard.calls_for(MARIE).first().unwrap().id
    }

    #[tokio::test]
    async fn the_first_to_answer_talks_with_the_tablet() {
        let switchboard = Arc::new(Switchboard::default());
        let mut ring = switchboard.ring(MARIE, TABLET, None);
        let id = only_call(&switchboard);
        assert!(switchboard.calls_for(PAUL).is_empty());
        assert!(switchboard.answer(id, PAUL).is_none(), "it is not for Paul");

        let mut member = switchboard.answer(id, MARIE).unwrap();
        assert!(switchboard.answer(id, MARIE).is_none(), "it is answered");
        assert!(switchboard.calls_for(MARIE).is_empty());
        let Answer::Accepted(mut tablet) = ring.answer().await else {
            panic!("nobody answered");
        };
        let offer = CallSignal::Offer("offer".to_owned());
        assert!(tablet.send(offer.clone()));
        assert_eq!(member.receive().await, Some(offer));
        drop(member);
        assert_eq!(tablet.receive().await, None, "the other side hung up");
    }

    #[tokio::test]
    async fn a_call_stops_ringing_when_declined_abandoned_or_placed_again() {
        let switchboard = Arc::new(Switchboard::default());
        let mut declined = switchboard.ring(MARIE, TABLET, None);
        assert!(switchboard.decline(only_call(&switchboard), MARIE));
        assert!(matches!(declined.answer().await, Answer::Declined));

        let mut older = switchboard.ring(MARIE, TABLET, None);
        let newer = switchboard.ring(MARIE, TABLET, None);
        assert!(matches!(older.answer().await, Answer::Replaced));
        drop(older);
        assert_eq!(switchboard.calls_for(MARIE).len(), 1);
        drop(newer);
        assert!(switchboard.calls_for(MARIE).is_empty());
    }
}
