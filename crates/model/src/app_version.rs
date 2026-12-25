use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// The version of an Android app, on a phone or a tablet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct AppVersion {
    major: u32,
    minor: u32,
    patch: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("a version has three numbers, such as 1.2.3")]
pub struct AppVersionError;

impl AppVersion {
    /// What both apps add to the browser's name: see `AppProduct.kt`.
    const PRODUCT: &str = "FamilyTablet/";

    pub const fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    pub fn try_new(text: &str) -> Result<Self, AppVersionError> {
        let mut numbers = text.split('.').map(str::parse);
        match (
            numbers.next(),
            numbers.next(),
            numbers.next(),
            numbers.next(),
        ) {
            (Some(Ok(major)), Some(Ok(minor)), Some(Ok(patch)), None) => {
                Ok(Self::new(major, minor, patch))
            }
            _ => Err(AppVersionError),
        }
    }

    /// The app that sends this `User-Agent`, or `None` for a browser and for an old app.
    pub fn from_user_agent(agent: &str) -> Option<Self> {
        let mut products = agent.split_whitespace();
        let version = products.find_map(|product| product.strip_prefix(Self::PRODUCT))?;
        Self::try_new(version).ok()
    }
}

impl fmt::Display for AppVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl TryFrom<String> for AppVersion {
    type Error = AppVersionError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::try_new(&text)
    }
}

impl From<AppVersion> for String {
    fn from(version: AppVersion) -> Self {
        version.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number() {
        let version = |text| AppVersion::try_new(text).unwrap();
        assert!(version("0.2.10") > version("0.2.9"));
        assert!(version("1.0.0") > version("0.9.9"));
        assert_eq!(version("0.2.3").to_string(), "0.2.3");
        for text in ["", "1.2", "1.2.3.4", "1.2.x", "1.2.-3", "1.2.99999999999"] {
            assert_eq!(AppVersion::try_new(text), Err(AppVersionError), "{text}");
        }
    }

    #[test]
    fn the_apps_give_their_version() {
        let browser = "Mozilla/5.0 (Linux; Android 14; wv) Chrome/140.0.0.0 Mobile Safari/537.36";
        assert_eq!(AppVersion::from_user_agent(browser), None);
        let page = format!("{browser} FamilyTablet/0.2.2");
        assert_eq!(
            AppVersion::from_user_agent(&page),
            Some(AppVersion::new(0, 2, 2))
        );
        assert_eq!(
            AppVersion::from_user_agent("FamilyTablet/1.0.12"),
            Some(AppVersion::new(1, 0, 12))
        );
        assert_eq!(AppVersion::from_user_agent("FamilyTablet/beta"), None);
    }
}
