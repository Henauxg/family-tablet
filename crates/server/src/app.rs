use std::sync::Arc;

use tokio::sync::{Semaphore, watch};

use crate::attempt_limiter::AttemptLimiter;
use crate::config::Transport;
use crate::photo_folder::PhotoFolder;
use crate::store::Store;
use crate::{password, secret};

/// Each password check takes 19 MB and some time, so only a few run at once.
const PASSWORD_CHECKS: usize = 2;
/// Converting a photo takes up to a few hundred MB.
const PHOTO_CONVERSIONS: usize = 1;

/// What every request shares.
#[derive(Clone)]
pub struct App {
    pub store: Store,
    pub photo_folder: PhotoFolder,
    pub transport: Transport,
    pub limiter: Arc<AttemptLimiter>,
    pub password_checks: Arc<Semaphore>,
    pub photo_conversions: Arc<Semaphore>,
    /// Checked for a name without an account, so that it takes as long as a wrong password.
    pub decoy_password_hash: Arc<str>,
    /// Wakes the tablets' sockets when what they show may have changed.
    pub changes: watch::Sender<()>,
    /// Wakes the live views when a tablet reports.
    pub reports: watch::Sender<()>,
}

impl App {
    pub fn try_new(
        store: Store,
        photo_folder: PhotoFolder,
        transport: Transport,
    ) -> anyhow::Result<Self> {
        Ok(Self {
            store,
            photo_folder,
            transport,
            limiter: Arc::default(),
            password_checks: Arc::new(Semaphore::new(PASSWORD_CHECKS)),
            photo_conversions: Arc::new(Semaphore::new(PHOTO_CONVERSIONS)),
            decoy_password_hash: password::hash(&secret::random_token()?)?.into(),
            changes: watch::Sender::new(()),
            reports: watch::Sender::new(()),
        })
    }
}
