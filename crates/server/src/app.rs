use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Bytes;
use axum::http::header;
use axum::response::IntoResponse;
use family_tablet_model::{AppVersion, FaceFrame, IceServer};
use tokio::sync::{Semaphore, watch};
use tokio::task;

use crate::api_error::ApiError;
use crate::attempt_limiter::AttemptLimiter;
use crate::config::Transport;
use crate::firebase::Firebase;
use crate::phones::Phones;
use crate::photo_conversion::{self, PhotoError};
use crate::photo_folder::PhotoFolder;
use crate::relay::Relay;
use crate::store::Store;
use crate::switchboard::Switchboard;
use crate::{password, secret};

/// Each password check takes 19 MB and some time, so only a few run at once.
const PASSWORD_CHECKS: usize = 2;
/// Converting a photo takes up to a few hundred MB.
const PHOTO_CONVERSIONS: usize = 1;

/// The server refuses an older phone app, which then has to update. `None` refuses nothing.
/// An app that does not give its version is older than any.
const OLDEST_PHONE_APP: Option<AppVersion> = None;

/// The image at an address never changes. Only the browser that asked may keep it.
const IMAGE_CACHING: &str = "private, max-age=31536000, immutable";

/// The services outside this server. Without them, calls stay within one network, and ring on the
/// open pages only.
#[derive(Default)]
pub struct OutsideServices {
    pub relay: Option<Relay>,
    pub firebase: Option<Firebase>,
}

/// What every request shares.
#[derive(Clone)]
pub struct App {
    pub store: Store,
    pub photo_folder: PhotoFolder,
    pub phone_app_file: PathBuf,
    pub oldest_phone_app: Option<AppVersion>,
    pub transport: Transport,
    pub switchboard: Arc<Switchboard>,
    pub phones: Phones,
    pub relay: Option<Arc<Relay>>,
    pub limiter: Arc<AttemptLimiter>,
    pub password_checks: Arc<Semaphore>,
    pub photo_conversions: Arc<Semaphore>,
    /// Checked for a name without an account, so that it takes as long as a wrong password.
    pub decoy_password_hash: Arc<str>,
    /// Wakes the tablets' sockets when what they show may have changed.
    pub changes: watch::Sender<()>,
    /// Wakes the live views when a tablet reports.
    pub reports: watch::Sender<()>,
    /// Wakes the lists of past calls when one ends.
    pub past_calls: watch::Sender<()>,
}

impl App {
    pub fn try_new(
        store: Store,
        photo_folder: PhotoFolder,
        phone_app_file: PathBuf,
        transport: Transport,
        services: OutsideServices,
    ) -> anyhow::Result<Self> {
        Ok(Self {
            phones: Phones::new(store.clone(), services.firebase.map(Arc::new)),
            relay: services.relay.map(Arc::new),
            store,
            photo_folder,
            phone_app_file,
            oldest_phone_app: OLDEST_PHONE_APP,
            transport,
            switchboard: Arc::default(),
            limiter: Arc::default(),
            password_checks: Arc::new(Semaphore::new(PASSWORD_CHECKS)),
            photo_conversions: Arc::new(Semaphore::new(PHOTO_CONVERSIONS)),
            decoy_password_hash: password::hash(&secret::random_token()?)?.into(),
            changes: watch::Sender::new(()),
            reports: watch::Sender::new(()),
            past_calls: watch::Sender::new(()),
        })
    }

    /// What helps one side of a call to reach the other.
    pub async fn ice_servers(&self) -> Vec<IceServer> {
        let Some(relay) = &self.relay else {
            return Vec::new();
        };
        relay.servers().await.unwrap_or_else(|error| {
            // Two sides on the same network still reach each other.
            tracing::error!("a call has no relay: {error:#}");
            Vec::new()
        })
    }

    /// Converts a photo, in its turn, and returns the name of the new file.
    pub async fn keep_photo(
        &self,
        file: Bytes,
        convert: impl FnOnce(&[u8]) -> Result<Vec<u8>, PhotoError> + Send + 'static,
    ) -> Result<String, ApiError> {
        let turn = self
            .photo_conversions
            .acquire()
            .await
            .map_err(|_| ApiError::Interrupted)?;
        let jpeg = task::spawn_blocking(move || convert(&file))
            .await
            .map_err(|_| ApiError::Interrupted)??;
        drop(turn);

        let file_name = format!("{}.jpg", secret::random_token()?);
        self.photo_folder.add(&file_name, &jpeg).await?;
        Ok(file_name)
    }

    /// Makes a contact's face from the photo in this file, and returns the name of the new file.
    pub async fn keep_face(&self, photo: &str, frame: FaceFrame) -> Result<String, ApiError> {
        let photo = self.photo_folder.read(photo).await?;
        self.keep_photo(photo.into(), move |photo| {
            photo_conversion::face(photo, frame)
        })
        .await
    }

    pub async fn photo_answer(
        &self,
        file_name: Option<String>,
    ) -> Result<impl IntoResponse + use<>, ApiError> {
        let file_name = file_name.ok_or(ApiError::NotFound)?;
        let jpeg = self.photo_folder.read(&file_name).await?;
        let headers = [
            (header::CONTENT_TYPE, "image/jpeg"),
            (header::CACHE_CONTROL, IMAGE_CACHING),
        ];
        Ok((headers, jpeg))
    }
}
