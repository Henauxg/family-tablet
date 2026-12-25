use std::net::SocketAddr;
use std::path::PathBuf;
use std::{env, fs};

use anyhow::{Context, bail};

use crate::public_address::PublicAddress;
use crate::relay::RelayKey;

const ADDRESS: &str = "FAMILY_TABLET_ADDRESS";
const DEFAULT_ADDRESS: &str = "127.0.0.1:3000";
/// The address that the family opens. Only an invitation needs it.
pub const PUBLIC_URL: &str = "FAMILY_TABLET_PUBLIC_URL";
const DATA_FOLDER: &str = "FAMILY_TABLET_DATA_FOLDER";
const DEFAULT_DATA_FOLDER: &str = "data";
/// The folder `dx build` writes to: it holds the tablet's page and the back-end's.
const WEB_FOLDER: &str = "FAMILY_TABLET_WEB_FOLDER";
const DEFAULT_WEB_FOLDER: &str = "target/dx";
/// The Android app that `just phone-app` builds, for the phones to install and update from.
const PHONE_APP_FILE: &str = "FAMILY_TABLET_PHONE_APP_FILE";
const DEFAULT_PHONE_APP_FILE: &str = "android/app/build/outputs/apk/release/app-release.apk";
/// Set to `true`, it lets browsers send the cookies without HTTPS, for a test on the local network.
const ALLOW_HTTP: &str = "FAMILY_TABLET_ALLOW_HTTP";

const RELAY_KEY_ID: &str = "FAMILY_TABLET_RELAY_KEY_ID";
const RELAY_KEY_SECRET: &str = "FAMILY_TABLET_RELAY_KEY_SECRET";
const FIREBASE_ACCOUNT_FILE: &str = "FAMILY_TABLET_FIREBASE_ACCOUNT_FILE";
const FIREBASE_APP_FILE: &str = "FAMILY_TABLET_FIREBASE_APP_FILE";

pub struct Config {
    pub address: SocketAddr,
    pub public_address: Option<PublicAddress>,
    pub data_folder: PathBuf,
    pub web_folder: PathBuf,
    pub phone_app_file: PathBuf,
    pub transport: Transport,
    pub relay: Option<RelayKey>,
    pub firebase: Option<FirebaseFiles>,
}

/// The content of the two files that Firebase gives.
pub struct FirebaseFiles {
    pub account: String,
    pub android_app: String,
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
            public_address: value(PUBLIC_URL)
                .map(|text| {
                    PublicAddress::parse(&text, transport)
                        .with_context(|| format!("`{PUBLIC_URL}` is not right: `{text}`"))
                })
                .transpose()?,
            data_folder: path(DATA_FOLDER, DEFAULT_DATA_FOLDER),
            web_folder: path(WEB_FOLDER, DEFAULT_WEB_FOLDER),
            phone_app_file: path(PHONE_APP_FILE, DEFAULT_PHONE_APP_FILE),
            transport,
            relay: both(RELAY_KEY_ID, RELAY_KEY_SECRET)?
                .map(|(id, secret)| RelayKey { id, secret }),
            firebase: both(FIREBASE_ACCOUNT_FILE, FIREBASE_APP_FILE)?
                .map(|(account, android_app)| {
                    anyhow::Ok(FirebaseFiles {
                        account: read(&account)?,
                        android_app: read(&android_app)?,
                    })
                })
                .transpose()?,
        })
    }
}

/// Two variables that go together, or neither of them.
fn both(first: &str, second: &str) -> anyhow::Result<Option<(String, String)>> {
    match (value(first), value(second)) {
        (Some(first), Some(second)) => Ok(Some((first, second))),
        (None, None) => Ok(None),
        _ => bail!("`{first}` and `{second}` go together: one of them is missing"),
    }
}

fn value(variable: &str) -> Option<String> {
    env::var(variable)
        .ok()
        .filter(|value| !value.trim().is_empty())
}

fn read(file: &str) -> anyhow::Result<String> {
    fs::read_to_string(file).with_context(|| format!("cannot read `{file}`"))
}

fn path(variable: &str, default: &str) -> PathBuf {
    env::var_os(variable).map_or_else(|| default.into(), PathBuf::from)
}
