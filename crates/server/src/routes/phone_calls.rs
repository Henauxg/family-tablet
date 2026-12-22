//! Calls to phones, through Twilio.

use axum::extract::State;
use axum::http::{HeaderMap, HeaderName, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::{Form, Json};
use chrono::Utc;
use family_tablet_model::{CallToken, ContactId, PhoneNumber, PhoneService, paths};

use crate::access::{PairedTablet, SignedInMember};
use crate::api_error::ApiError;
use crate::app::App;
use crate::twilio;

const SIGNATURE: HeaderName = HeaderName::from_static("x-twilio-signature");
const FROM: &str = "From";

pub async fn service(State(app): State<App>, _member: SignedInMember) -> Json<PhoneService> {
    Json(match app.twilio {
        Some(_) => PhoneService::Ready,
        None => PhoneService::NotSetUp,
    })
}

pub async fn token(
    State(app): State<App>,
    tablet: PairedTablet,
) -> Result<Json<CallToken>, ApiError> {
    let twilio = app.twilio.as_ref().ok_or(ApiError::CallsNotSetUp)?;
    let token = twilio
        .token(tablet.id, Utc::now())
        .map_err(ApiError::CallToken)?;
    Ok(Json(CallToken { token }))
}

/// Twilio asks which number to dial for a call that a tablet started.
pub async fn webhook(
    State(app): State<App>,
    headers: HeaderMap,
    Form(parameters): Form<Vec<(String, String)>>,
) -> Result<Response, ApiError> {
    let twilio = app.twilio.as_ref().ok_or(ApiError::CallsNotSetUp)?;
    let signature = headers.get(SIGNATURE).and_then(|value| value.to_str().ok());
    if !signature.is_some_and(|signature| twilio.has_signed(signature, &parameters)) {
        tracing::warn!(
            "a call was refused, as Twilio did not sign it: if a tablet placed it, check the auth \
             token and the public address"
        );
        return Ok(StatusCode::FORBIDDEN.into_response());
    }
    let answer = match number_to_dial(&app, &parameters).await? {
        Some(number) => twilio.dial(&number),
        None => {
            tracing::warn!("a call was refused, as its tablet or its contact was removed");
            twilio::REFUSAL.to_owned()
        }
    };
    Ok(([(header::CONTENT_TYPE, "text/xml")], answer).into_response())
}

/// Only a connected tablet can call, and only the family's contacts.
async fn number_to_dial(
    app: &App,
    parameters: &[(String, String)],
) -> Result<Option<PhoneNumber>, ApiError> {
    let parameter = |name| {
        let found = parameters.iter().find(|(key, _)| key == name);
        found.map(|(_, value)| value.as_str())
    };
    let Some(tablet) = parameter(FROM).and_then(twilio::calling_tablet) else {
        return Ok(None);
    };
    if !app.store.has_tablet(tablet).await? {
        return Ok(None);
    }
    let contact = parameter(paths::CALLED_CONTACT).and_then(|id| id.parse().ok());
    let Some(contact) = contact.map(ContactId::new) else {
        return Ok(None);
    };
    let contacts = app.store.contacts().await?;
    let contact = contacts.into_iter().find(|known| known.id == contact);
    Ok(contact.and_then(|contact| contact.draft.phone))
}
