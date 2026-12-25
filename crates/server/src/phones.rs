use std::sync::Arc;
use std::time::Duration;

use family_tablet_model::{CallId, MemberId, TabletId};
use jiff::Timestamp;
use tokio::sync::oneshot;
use tokio::task::JoinSet;
use tokio::time;

use crate::firebase::{Delivery, Firebase, PhoneMessage, RingingCall};
use crate::store::Store;

/// As long as a call rings. Later, the message is of no use.
const MESSAGE_LIFETIME: Duration = Duration::from_secs(45);
const ATTEMPTS: u32 = 3;
const RETRY_DELAY: Duration = Duration::from_secs(1);

/// The family's phones, which ring even when the app is closed.
#[derive(Clone)]
pub struct Phones {
    store: Store,
    /// `None` when the family has no Firebase project: only the open pages ring.
    firebase: Option<Arc<Firebase>>,
}

/// The phones stop ringing when it goes.
pub struct RingingPhones {
    _stop: oneshot::Sender<()>,
}

impl Phones {
    pub fn new(store: Store, firebase: Option<Arc<Firebase>>) -> Self {
        Self { store, firebase }
    }

    pub fn firebase(&self) -> Option<&Firebase> {
        self.firebase.as_deref()
    }

    /// Rings on the phones of `member`.
    pub fn ring(&self, member: MemberId, tablet: TabletId, call: CallId) -> RingingPhones {
        let (stop, stopped) = oneshot::channel::<()>();
        if let Some(firebase) = self.firebase.clone() {
            let store = self.store.clone();
            tokio::spawn(async move {
                let call = RingingCall {
                    call: call.get().to_string(),
                    tablet: tablet.get().to_string(),
                };
                send_to_all(&store, &firebase, member, PhoneMessage::Ring(call.clone())).await;
                // It says nothing: it only ends when the call no longer rings.
                let _ = stopped.await;
                send_to_all(&store, &firebase, member, PhoneMessage::Stop(call)).await;
            });
        }
        RingingPhones { _stop: stop }
    }

    /// Rings on one phone after `delay`, without a call. It returns `false` when no phone can ring.
    pub fn test(&self, installation_id: String, delay: Duration) -> bool {
        let Some(firebase) = self.firebase.clone() else {
            return false;
        };
        let store = self.store.clone();
        tokio::spawn(async move {
            time::sleep(delay).await;
            send(store, firebase, installation_id, PhoneMessage::Test).await;
        });
        true
    }
}

/// Returns once each phone's message is sent, or given up.
async fn send_to_all(
    store: &Store,
    firebase: &Arc<Firebase>,
    member: MemberId,
    message: PhoneMessage,
) {
    let ids = match store.installation_ids(member, Timestamp::now()).await {
        Ok(ids) => ids,
        Err(error) => return tracing::error!("the phones of a member are not known: {error}"),
    };
    let mut messages = JoinSet::new();
    for id in ids {
        messages.spawn(send(
            store.clone(),
            Arc::clone(firebase),
            id,
            message.clone(),
        ));
    }
    messages.join_all().await;
}

async fn send(store: Store, firebase: Arc<Firebase>, id: String, message: PhoneMessage) {
    for attempt in 1..=ATTEMPTS {
        if attempt > 1 {
            time::sleep(RETRY_DELAY).await;
        }
        match firebase.send(&id, &message, MESSAGE_LIFETIME).await {
            Ok(Delivery::Sent) => return,
            Ok(Delivery::UnknownPhone) => {
                if let Err(error) = store.remove_phone(&id).await {
                    tracing::warn!("a phone without the app is not removed: {error}");
                }
                return;
            }
            Err(error) => tracing::warn!("a phone is not told to ring ({attempt}): {error:#}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_firebase::FakeFirebase;
    use tempfile::TempDir;

    #[tokio::test]
    async fn a_test_rings_on_the_phone_that_asked() {
        let folder = TempDir::new().unwrap();
        let store = Store::open(&folder.path().join("test.db")).await.unwrap();
        let mut fake = FakeFirebase::start().await;
        let phones = Phones::new(store.clone(), Some(Arc::new(fake.firebase)));
        assert!(phones.test("phone".to_owned(), Duration::ZERO));
        let message = fake.messages.recv().await.unwrap();
        assert_eq!(message.pointer("/message/fid").unwrap(), "phone");
        assert_eq!(
            message.pointer("/message/data").unwrap(),
            &serde_json::json!({ "kind": "test" })
        );

        assert!(!Phones::new(store, None).test("phone".to_owned(), Duration::ZERO));
    }
}
