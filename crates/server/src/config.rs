use std::env;
use std::net::SocketAddr;
use std::path::PathBuf;

use anyhow::Context;

use crate::twilio::Twilio;

const ADDRESS: &str = "FAMILY_TABLET_ADDRESS";
const DEFAULT_ADDRESS: &str = "127.0.0.1:3000";
const DATA_FOLDER: &str = "FAMILY_TABLET_DATA_FOLDER";
const DEFAULT_DATA_FOLDER: &str = "data";
/// The folder `dx build` writes to: it holds the tablet's page and the back-end's.
const WEB_FOLDER: &str = "FAMILY_TABLET_WEB_FOLDER";
const DEFAULT_WEB_FOLDER: &str = "target/dx";
/// Set to `true`, it lets browsers send the cookies without HTTPS, for a test on the local network.
const ALLOW_HTTP: &str = "FAMILY_TABLET_ALLOW_HTTP";

pub struct Config {
    pub address: SocketAddr,
    pub data_folder: PathBuf,
    pub web_folder: PathBuf,
    pub transport: Transport,
    /// Without it, the tablets cannot call.
    pub twilio: Option<Twilio>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    HttpsOnly,
    HttpAllowed,
}

impl Config {
    pub fn from_environment() -> anyhow::Result<Self> {
        let address = env::var(ADDRESS).unwrap_or_else(|_| DEFAULT_ADDRESS.to_owned());
        let address: SocketAddr = address
            .parse()
            .with_context(|| format!("`{ADDRESS}` is not an address: `{address}`"))?;
        let transport = match env::var(ALLOW_HTTP).as_deref() {
            Ok("true") => Transport::HttpAllowed,
            _ => Transport::HttpsOnly,
        };
        Ok(Self {
            address,
            data_folder: folder(DATA_FOLDER, DEFAULT_DATA_FOLDER),
            web_folder: folder(WEB_FOLDER, DEFAULT_WEB_FOLDER),
            transport,
            twilio: Twilio::from_variables(|name| env::var(name).ok())?,
        })
    }
}

fn folder(variable: &str, default: &str) -> PathBuf {
    env::var_os(variable).map_or_else(|| default.into(), PathBuf::from)
}
