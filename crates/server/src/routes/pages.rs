use std::path::{Path, PathBuf};

use axum::Router;
use axum::http::{HeaderValue, Response, header};
use family_tablet_model::paths;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeaderLayer;

use crate::security_headers;

const ADMIN_PAGE: &str = "/";
const ASSETS: &str = "/assets";
const ADMIN_CRATE: &str = "family_tablet_admin";
const TABLET_CRATE: &str = "family_tablet_page";
/// Where `dx build --release --platform web` puts a crate's page.
const BUILD_FOLDER: &str = "release/web/public";

const REVALIDATE: &str = "no-cache";
const KEEP: &str = "public, max-age=31536000, immutable";

pub fn router(web_folder: &Path) -> Router {
    let admin = page_folder(web_folder, ADMIN_CRATE);
    let tablet = page_folder(web_folder, TABLET_CRATE);
    // The name of an asset holds a hash of its content, so the two pages can share one address.
    let assets = ServeDir::new(admin.join("assets")).fallback(ServeDir::new(tablet.join("assets")));
    let assets = Router::new()
        .fallback_service(assets)
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            asset_caching,
        ));
    let admin_page = ServeFile::new(admin.join("index.html"));
    let tablet_page = Router::new().route_service(
        paths::TABLET_PAGE,
        ServeFile::new(tablet.join("index.html")),
    );
    Router::new()
        .route_service(ADMIN_PAGE, admin_page.clone())
        .route_service(paths::INVITATION_PAGE, admin_page)
        .merge(security_headers::add_to_tablet_page(tablet_page))
        .nest(ASSETS, assets)
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CACHE_CONTROL,
            HeaderValue::from_static(REVALIDATE),
        ))
}

/// An asset never changes under its name. A tablet that checks it again also writes it again, and
/// loses it when the power goes at that time: its page then needs the internet to start.
fn asset_caching<B>(answer: &Response<B>) -> Option<HeaderValue> {
    let is_found = answer.status().is_success() || answer.status().is_redirection();
    Some(HeaderValue::from_static(if is_found {
        KEEP
    } else {
        REVALIDATE
    }))
}

fn page_folder(web_folder: &Path, name: &str) -> PathBuf {
    let folder = web_folder.join(name).join(BUILD_FOLDER);
    if !folder.is_dir() {
        tracing::warn!("no page in {}: build it with dx first", folder.display());
    }
    folder
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use std::fs;
    use tempfile::TempDir;
    use tower::ServiceExt;

    #[tokio::test]
    async fn a_browser_keeps_the_assets_and_checks_the_pages() {
        let folder = TempDir::new().unwrap();
        for (name, asset) in [(ADMIN_CRATE, "admin.js"), (TABLET_CRATE, "tablet.js")] {
            let page = folder.path().join(name).join(BUILD_FOLDER);
            fs::create_dir_all(page.join("assets")).unwrap();
            fs::write(page.join("index.html"), "page").unwrap();
            fs::write(page.join("assets").join(asset), "script").unwrap();
        }
        let router = router(folder.path());
        for (path, status, caching) in [
            (ADMIN_PAGE, StatusCode::OK, REVALIDATE),
            (paths::INVITATION_PAGE, StatusCode::OK, REVALIDATE),
            (paths::TABLET_PAGE, StatusCode::OK, REVALIDATE),
            ("/assets/admin.js", StatusCode::OK, KEEP),
            ("/assets/tablet.js", StatusCode::OK, KEEP),
            ("/assets/missing.js", StatusCode::NOT_FOUND, REVALIDATE),
        ] {
            let request = Request::get(path).body(Body::empty()).unwrap();
            let answer = router.clone().oneshot(request).await.unwrap();
            assert_eq!(answer.status(), status, "{path}");
            assert_eq!(answer.headers()[header::CACHE_CONTROL], caching, "{path}");
        }
    }
}
