use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use chrono::{TimeDelta, Utc};
use family_tablet_model::{Event, EventDraft, EventId};

use crate::access::SignedInMember;
use crate::api_error::ApiError;
use crate::app::App;

/// How long the back-end still lists a past event.
const HISTORY: TimeDelta = TimeDelta::days(30);

pub async fn list(
    State(app): State<App>,
    _member: SignedInMember,
) -> Result<Json<Vec<Event>>, ApiError> {
    Ok(Json(
        app.store
            .events_since((Utc::now() - HISTORY).naive_utc())
            .await?,
    ))
}

pub async fn add(
    State(app): State<App>,
    member: SignedInMember,
    Json(draft): Json<EventDraft>,
) -> Result<StatusCode, ApiError> {
    app.store.add_event(&member.name, &draft).await?;
    app.changes.send_replace(());
    Ok(StatusCode::NO_CONTENT)
}

pub async fn update(
    State(app): State<App>,
    _member: SignedInMember,
    Path(id): Path<u32>,
    Json(draft): Json<EventDraft>,
) -> Result<StatusCode, ApiError> {
    let found = app.store.update_event(EventId::new(id), &draft).await?;
    finish_change(&app, found)
}

pub async fn remove(
    State(app): State<App>,
    _member: SignedInMember,
    Path(id): Path<u32>,
) -> Result<StatusCode, ApiError> {
    let found = app.store.remove_event(EventId::new(id)).await?;
    finish_change(&app, found)
}

fn finish_change(app: &App, found: bool) -> Result<StatusCode, ApiError> {
    if !found {
        return Err(ApiError::NotFound);
    }
    app.changes.send_replace(());
    Ok(StatusCode::NO_CONTENT)
}
