//! The server behind the tablet and the family's back-end.

mod routes;

use std::env;
use std::net::SocketAddr;

use anyhow::Context;
use tokio::net::TcpListener;

const ADDRESS_VARIABLE: &str = "FAMILY_TABLET_ADDRESS";
const DEFAULT_ADDRESS: &str = "127.0.0.1:3000";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let address = env::var(ADDRESS_VARIABLE).unwrap_or_else(|_| DEFAULT_ADDRESS.to_owned());
    let address: SocketAddr = address
        .parse()
        .with_context(|| format!("`{ADDRESS_VARIABLE}` is not an address: `{address}`"))?;
    let listener = TcpListener::bind(address)
        .await
        .with_context(|| format!("cannot listen on {address}"))?;

    tracing::info!("listening on http://{address}");
    axum::serve(listener, routes::router())
        .await
        .context("the server stopped")
}
