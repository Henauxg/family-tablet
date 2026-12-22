use axum::Router;
use axum::http::{HeaderName, HeaderValue, header};
use tower_http::set_header::SetResponseHeaderLayer;

use crate::config::Transport;

/// Only this server's own scripts, styles and pictures, and no other site may frame the pages.
/// `wasm-unsafe-eval` lets the pages run their WebAssembly, and no JavaScript text.
const CONTENT_POLICY: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; \
    style-src 'self'; img-src 'self' data:; connect-src 'self'; media-src 'self'; \
    base-uri 'none'; form-action 'none'; frame-ancestors 'none'";
const PERMISSIONS: &str = "camera=(), geolocation=(), microphone=(self)";
const TABLET_PERMISSIONS: &str = "camera=(self), geolocation=(), microphone=(self)";
const PERMISSIONS_POLICY: HeaderName = HeaderName::from_static("permissions-policy");
const ONE_YEAR: &str = "max-age=31536000";

pub fn add_to(router: Router, transport: Transport) -> Router {
    let headers = [
        (header::CONTENT_SECURITY_POLICY, CONTENT_POLICY),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::X_FRAME_OPTIONS, "DENY"),
        (header::REFERRER_POLICY, "no-referrer"),
        (PERMISSIONS_POLICY, PERMISSIONS),
    ];
    let https = (transport == Transport::HttpsOnly)
        .then_some((header::STRICT_TRANSPORT_SECURITY, ONE_YEAR));
    headers
        .into_iter()
        .chain(https)
        .fold(router, |router, (name, value)| {
            router.layer(SetResponseHeaderLayer::if_not_present(
                name,
                HeaderValue::from_static(value),
            ))
        })
}

/// Lets the tablet's page use the camera. `add_to` leaves the header as it is.
pub fn add_to_tablet_page(router: Router) -> Router {
    router.layer(SetResponseHeaderLayer::overriding(
        PERMISSIONS_POLICY,
        HeaderValue::from_static(TABLET_PERMISSIONS),
    ))
}
