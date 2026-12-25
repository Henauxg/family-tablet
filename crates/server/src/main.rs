//! The server behind the tablet and the family's back-end.

mod access;
mod api_error;
mod apk;
mod app;
mod attempt_limiter;
mod command;
mod config;
#[cfg(test)]
mod fake_firebase;
mod firebase;
mod password;
mod phones;
mod photo_conversion;
mod photo_folder;
mod public_address;
mod relay;
mod routes;
mod same_origin;
mod secret;
mod security_headers;
mod store;
mod switchboard;

use std::env;

use crate::command::Command;
use crate::config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let command = Command::parse(env::args().skip(1))?;
    command.run(Config::from_environment()?).await
}
