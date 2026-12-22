//! The server behind the tablet and the family's back-end.

mod routes;

use std::env;
use std::net::SocketAddr;
use std::path::PathBuf;

use anyhow::Context;
use tokio::net::TcpListener;

const ADDRESS_VARIABLE: &str = "FAMILY_TABLET_ADDRESS";
const DEFAULT_ADDRESS: &str = "127.0.0.1:3000";
const WEB_FOLDER_VARIABLE: &str = "FAMILY_TABLET_WEB_FOLDER";
/// Where `dx build --release` puts the tablet's page.
const DEFAULT_WEB_FOLDER: &str = "target/dx/family_tablet_screen/release/web/public";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let address = env::var(ADDRESS_VARIABLE).unwrap_or_else(|_| DEFAULT_ADDRESS.to_owned());
    let address: SocketAddr = address
        .parse()
        .with_context(|| format!("`{ADDRESS_VARIABLE}` is not an address: `{address}`"))?;
    let web_folder =
        env::var_os(WEB_FOLDER_VARIABLE).map_or_else(|| DEFAULT_WEB_FOLDER.into(), PathBuf::from);
    if !web_folder.is_dir() {
        tracing::warn!("no tablet page in {}: build it first", web_folder.display());
    }
    let listener = TcpListener::bind(address)
        .await
        .with_context(|| format!("cannot listen on {address}"))?;

    tracing::info!("listening on http://{address}");
    axum::serve(listener, routes::router(&web_folder))
        .await
        .context("the server stopped")
}
