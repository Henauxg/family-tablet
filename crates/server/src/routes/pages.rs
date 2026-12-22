use std::path::{Path, PathBuf};

use axum::Router;
use axum::http::{HeaderValue, header};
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

pub fn router(web_folder: &Path) -> Router {
    let admin = page_folder(web_folder, ADMIN_CRATE);
    let tablet = page_folder(web_folder, TABLET_CRATE);
    // The name of an asset holds a hash of its content, so the two pages can share one address.
    let assets = ServeDir::new(admin.join("assets")).fallback(ServeDir::new(tablet.join("assets")));
    let tablet_page = Router::new().route_service(
        paths::TABLET_PAGE,
        ServeFile::new(tablet.join("index.html")),
    );
    let revalidate = HeaderValue::from_static("no-cache");
    Router::new()
        .route_service(ADMIN_PAGE, ServeFile::new(admin.join("index.html")))
        .merge(security_headers::add_to_tablet_page(tablet_page))
        .nest_service(ASSETS, assets)
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            revalidate,
        ))
}

fn page_folder(web_folder: &Path, name: &str) -> PathBuf {
    let folder = web_folder.join(name).join(BUILD_FOLDER);
    if !folder.is_dir() {
        tracing::warn!("no page in {}: build it with dx first", folder.display());
    }
    folder
}
