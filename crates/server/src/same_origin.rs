use axum::extract::Request;
use axum::http::{HeaderMap, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

/// Refuses a change, or a socket, asked for by another site's page in the browser of someone
/// signed in. Browsers name the page's site in `Origin`, and no page can change it.
pub async fn check(request: Request, next: Next) -> Response {
    let headers = request.headers();
    let reads_only = matches!(*request.method(), Method::GET | Method::HEAD);
    if (reads_only && !headers.contains_key(header::UPGRADE)) || is_same_origin(headers) {
        next.run(request).await
    } else {
        StatusCode::FORBIDDEN.into_response()
    }
}

fn is_same_origin(headers: &HeaderMap) -> bool {
    let text = |name| headers.get(name).and_then(|value| value.to_str().ok());
    let origin = text(header::ORIGIN).and_then(|origin| origin.split_once("://"));
    match (origin, text(header::HOST)) {
        (Some((_, origin_host)), Some(host)) => origin_host.eq_ignore_ascii_case(host),
        _ => false,
    }
}
