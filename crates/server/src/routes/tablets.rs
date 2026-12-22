//! The tablets, as the family manages them.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use chrono::{TimeDelta, Utc};
use family_tablet_model::{PairingCode, Tablet, TabletId};

use crate::access::SignedInMember;
use crate::api_error::ApiError;
use crate::app::App;
use crate::attempt_limiter::Target;
use crate::secret;
use crate::secret::SecretHash;

const CODE_LIFETIME: TimeDelta = TimeDelta::minutes(10);

pub async fn list(
    State(app): State<App>,
    _member: SignedInMember,
) -> Result<Json<Vec<Tablet>>, ApiError> {
    Ok(Json(app.store.tablets().await?))
}

pub async fn create_code(
    State(app): State<App>,
    _member: SignedInMember,
) -> Result<Json<PairingCode>, ApiError> {
    let code = secret::random_code()?;
    app.store
        .set_pairing_code(&SecretHash::of(&code), Utc::now() + CODE_LIFETIME)
        .await?;
    // Failed guesses were at an older code.
    app.limiter.clear(Target::Pairing).await;
    Ok(Json(PairingCode { code }))
}

pub async fn remove(
    State(app): State<App>,
    _member: SignedInMember,
    Path(id): Path<u32>,
) -> Result<StatusCode, ApiError> {
    if !app.store.remove_tablet(TabletId::new(id)).await? {
        return Err(ApiError::NotFound);
    }
    // Its socket finds out and closes.
    app.changes.send_replace(());
    Ok(StatusCode::NO_CONTENT)
}
