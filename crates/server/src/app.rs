use std::sync::Arc;

use tokio::sync::{Semaphore, watch};

use crate::attempt_limiter::AttemptLimiter;
use crate::config::Transport;
use crate::store::Store;
use crate::{password, secret};

/// Each password check takes 19 MB and some time, so only a few run at once.
const PASSWORD_CHECKS: usize = 2;

/// What every request shares.
#[derive(Clone)]
pub struct App {
    pub store: Store,
    pub transport: Transport,
    pub limiter: Arc<AttemptLimiter>,
    pub password_checks: Arc<Semaphore>,
    /// Checked for a name without an account, so that it takes as long as a wrong password.
    pub decoy_password_hash: Arc<str>,
    /// Wakes the tablets' sockets when what they show may have changed.
    pub changes: watch::Sender<()>,
}

impl App {
    pub fn try_new(store: Store, transport: Transport) -> anyhow::Result<Self> {
        Ok(Self {
            store,
            transport,
            limiter: Arc::default(),
            password_checks: Arc::new(Semaphore::new(PASSWORD_CHECKS)),
            decoy_password_hash: password::hash(&secret::random_token()?)?.into(),
            changes: watch::Sender::new(()),
        })
    }
}
