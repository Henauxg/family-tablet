//! Who a request comes from, by its cookie.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::{Cookie, SameSite};
use family_tablet_model::{Member, MemberId, TabletId};
use jiff::{SignedDuration, Timestamp};
use time::Duration;

use crate::api_error::ApiError;
use crate::app::App;
use crate::config::Transport;
use crate::secret::SecretHash;

/// A family member who signed in.
pub struct SignedInMember {
    pub id: MemberId,
    pub name: String,
    pub token: String,
    pub session: SecretHash,
}

/// A tablet the family connected.
pub struct PairedTablet {
    pub id: TabletId,
    pub token: String,
}

/// A family member or a tablet, who both see the photos.
pub struct Viewer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CookieKind {
    Member,
    /// A member's, in the Android app.
    Phone,
    Tablet,
}

impl CookieKind {
    /// Browsers accept the `__Host-` prefix only over HTTPS, and only for this exact host.
    fn name(self, transport: Transport) -> &'static str {
        match (self, transport) {
            (Self::Member | Self::Phone, Transport::HttpsOnly) => "__Host-member",
            (Self::Member | Self::Phone, Transport::HttpAllowed) => "member",
            (Self::Tablet, Transport::HttpsOnly) => "__Host-tablet",
            (Self::Tablet, Transport::HttpAllowed) => "tablet",
        }
    }

    fn lifetime_days(self) -> i64 {
        match self {
            Self::Member => 90,
            // The longest that browsers keep one. Each visit renews it.
            Self::Phone | Self::Tablet => 400,
        }
    }

    pub fn expires_at(self, now: Timestamp) -> Timestamp {
        now + SignedDuration::from_hours(24 * self.lifetime_days())
    }

    pub fn cookie(self, token: String, transport: Transport) -> Cookie<'static> {
        self.build(token, self.lifetime_days(), transport)
    }

    pub fn expired_cookie(self, transport: Transport) -> Cookie<'static> {
        self.build(String::new(), 0, transport)
    }

    pub fn is_in(self, jar: &CookieJar, transport: Transport) -> bool {
        jar.get(self.name(transport)).is_some()
    }

    fn build(self, token: String, lifetime_days: i64, transport: Transport) -> Cookie<'static> {
        Cookie::build((self.name(transport), token))
            .path("/")
            .http_only(true)
            .same_site(SameSite::Strict)
            .secure(transport == Transport::HttpsOnly)
            .max_age(Duration::days(lifetime_days))
            .build()
    }

    fn token(self, parts: &Parts, transport: Transport) -> Result<String, ApiError> {
        CookieJar::from_headers(&parts.headers)
            .get(self.name(transport))
            .map(|cookie| cookie.value().to_owned())
            .ok_or(ApiError::Unauthorized)
    }
}

impl FromRequestParts<App> for SignedInMember {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self, ApiError> {
        let token = CookieKind::Member.token(parts, app.transport)?;
        let session = SecretHash::of(&token);
        let member = app.store.session_member(&session, Timestamp::now()).await?;
        let Member { id, name } = member.ok_or(ApiError::Unauthorized)?;
        Ok(Self {
            id,
            name,
            token,
            session,
        })
    }
}

impl FromRequestParts<App> for PairedTablet {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self, ApiError> {
        let token = CookieKind::Tablet.token(parts, app.transport)?;
        let id = app.store.tablet_with_token(&SecretHash::of(&token)).await?;
        Ok(Self {
            id: id.ok_or(ApiError::Unauthorized)?,
            token,
        })
    }
}

impl FromRequestParts<App> for Viewer {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self, ApiError> {
        match SignedInMember::from_request_parts(parts, app).await {
            Ok(_) => Ok(Self),
            Err(ApiError::Unauthorized) => PairedTablet::from_request_parts(parts, app)
                .await
                .map(|_| Self),
            Err(error) => Err(error),
        }
    }
}
