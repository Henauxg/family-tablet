use axum::Json;
use axum::extract::State;
use family_tablet_model::Member;

use crate::access::SignedInMember;
use crate::api_error::ApiError;
use crate::app::App;

pub async fn list(
    State(app): State<App>,
    _member: SignedInMember,
) -> Result<Json<Vec<Member>>, ApiError> {
    Ok(Json(app.store.members().await?))
}
