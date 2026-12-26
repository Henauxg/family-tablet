use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use family_tablet_model::{SettingsChange, TabletSettings};

use crate::access::SignedInMember;
use crate::api_error::ApiError;
use crate::app::App;

pub async fn show(
    State(app): State<App>,
    _member: SignedInMember,
) -> Result<Json<TabletSettings>, ApiError> {
    Ok(Json(app.store.settings().await?))
}

pub async fn update(
    State(app): State<App>,
    _member: SignedInMember,
    Json(settings): Json<SettingsChange>,
) -> Result<StatusCode, ApiError> {
    app.store.set_settings(settings).await?;
    app.changes.send_replace(());
    Ok(StatusCode::NO_CONTENT)
}
