//! Who a request comes from, by its cookie.

use axum::extract::FromRequestParts;
use axum::http::header;
use axum::http::request::Parts;
use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::{Cookie, SameSite};
use family_tablet_model::{AppVersion, Member, MemberId, TabletId};
use jiff::{SignedDuration, Timestamp};
use time::Duration;

use crate::api_error::ApiError;
use crate::app::App;
use crate::config::Transport;
use crate::secret::SecretHash;
use crate::store::StoredSession;

/// A phone asks for several things at once: only the first one writes the time of its contact.
const CONTACT_PRECISION: SignedDuration = SignedDuration::from_mins(10);

/// A family member who signed in, in a browser or in a phone app that is recent enough.
pub struct SignedInMember {
    pub id: MemberId,
    pub name: String,
    pub token: String,
    pub session: SecretHash,
}

/// The same, also in a phone app that the server refuses: it can still update, and sign out.
pub struct MemberInAnyApp(pub SignedInMember);

/// A tablet the family connected.
pub struct PairedTablet {
    pub id: TabletId,
    pub token: String,
}

/// A family member or a tablet, who both see the photos.
pub struct Viewer;

/// What a family member uses.
enum Client {
    Browser,
    /// An app that never gave its version has `None`, which is older than any.
    PhoneApp(Option<AppVersion>),
}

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
        let (member, client) = identify(parts, app).await?;
        match client {
            Client::PhoneApp(version) if version < app.oldest_phone_app => Err(ApiError::AppTooOld),
            Client::PhoneApp(_) | Client::Browser => Ok(member),
        }
    }
}

impl FromRequestParts<App> for MemberInAnyApp {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self, ApiError> {
        let (member, _) = identify(parts, app).await?;
        Ok(Self(member))
    }
}

impl FromRequestParts<App> for PairedTablet {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self, ApiError> {
        let token = CookieKind::Tablet.token(parts, app.transport)?;
        let tablet = app.store.tablet_with_token(&SecretHash::of(&token)).await?;
        let tablet = tablet.ok_or(ApiError::Unauthorized)?;
        if let Some(version) = app_version(parts)
            && tablet.app_version != Some(version)
        {
            app.store.set_tablet_app_version(tablet.id, version).await?;
        }
        Ok(Self {
            id: tablet.id,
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

/// Who sends this request, and with what. It keeps the version and the time of a phone app.
async fn identify(parts: &Parts, app: &App) -> Result<(SignedInMember, Client), ApiError> {
    let token = CookieKind::Member.token(parts, app.transport)?;
    let session = SecretHash::of(&token);
    let now = Timestamp::now();
    let stored = app.store.session(&session, now).await?;
    let StoredSession {
        member: Member { id, name },
        is_phone,
        app_version: known_version,
        last_contact,
    } = stored.ok_or(ApiError::Unauthorized)?;

    // The app 0.2.2 gives its version in some requests only.
    let sent_version = app_version(parts);
    let version = sent_version.or(known_version);
    let client = if is_phone || version.is_some() {
        let is_recent = last_contact.is_some_and(|last| now - last < CONTACT_PRECISION);
        if version != known_version || !is_recent {
            app.store
                .set_phone_contact(&session, sent_version, now)
                .await?;
        }
        Client::PhoneApp(version)
    } else {
        Client::Browser
    };
    let member = SignedInMember {
        id,
        name,
        token,
        session,
    };
    Ok((member, client))
}

fn app_version(parts: &Parts) -> Option<AppVersion> {
    let agent = parts.headers.get(header::USER_AGENT)?;
    AppVersion::from_user_agent(agent.to_str().ok()?)
}
