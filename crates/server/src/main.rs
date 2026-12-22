//! The server behind the tablet and the family's back-end.

mod access;
mod api_error;
mod app;
mod attempt_limiter;
mod command;
mod config;
mod password;
mod photo_conversion;
mod photo_folder;
mod routes;
mod same_origin;
mod secret;
mod security_headers;
mod store;
mod switchboard;
mod twilio;

use std::env;

use crate::command::Command;
use crate::config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let command = Command::parse(env::args().skip(1))?;
    command.run(Config::from_environment()?).await
}
