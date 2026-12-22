use std::path::Path;

use axum::{Router, routing};
use tower_http::services::ServeDir;

const HEALTH_PATH: &str = "/health";

/// Serves the API, and the tablet's page from `web_folder`.
pub fn router(web_folder: &Path) -> Router {
    Router::new()
        .route(HEALTH_PATH, routing::get(health))
        .fallback_service(ServeDir::new(web_folder))
}

async fn health() -> &'static str {
    "ok"
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_answers_ok() {
        let request = Request::get("/health").body(Body::empty()).unwrap();
        let response = router(Path::new("no-page")).oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }
}
