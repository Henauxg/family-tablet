use std::fmt;

use anyhow::{Context, ensure};
use family_tablet_model::paths;
use reqwest::Url;

use crate::config::Transport;

/// Where the family reaches the server, such as `https://famille.example`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicAddress(String);

impl PublicAddress {
    /// Without HTTPS, anyone on the way could read the password: only a test may go without.
    pub fn parse(text: &str, transport: Transport) -> anyhow::Result<Self> {
        let url = Url::parse(text.trim()).context("it must look like https://famille.example")?;
        let is_test = transport == Transport::HttpAllowed || url.host_str() == Some("localhost");
        ensure!(
            url.scheme() == "https" || (url.scheme() == "http" && is_test),
            "it must start with https://"
        );
        let is_origin = url.path() == "/" && url.query().is_none() && url.fragment().is_none();
        ensure!(
            is_origin && url.username().is_empty() && url.password().is_none(),
            "it must end after the name of the server"
        );
        Ok(Self(url.origin().ascii_serialization()))
    }

    /// Browsers keep what follows the `#` to themselves, so no log of a server or a proxy has it.
    pub fn invitation_link(&self, code: &str) -> String {
        format!("{self}{}#{code}", paths::INVITATION_PAGE)
    }
}

impl fmt::Display for PublicAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_starts_with_the_address_of_the_server() {
        let address = PublicAddress::parse(" https://Famille.example/ ", Transport::HttpsOnly);
        assert_eq!(
            address.unwrap().invitation_link("7K3M-QXWP"),
            "https://famille.example/invitation#7K3M-QXWP"
        );
    }

    #[test]
    fn an_address_that_would_give_a_bad_link_is_refused() {
        for text in [
            "famille.example",
            "http://famille.example",
            "ftp://famille.example",
            "https://famille.example/tablette",
            "https://famille.example/?a=b",
            "https://marie@famille.example",
        ] {
            let address = PublicAddress::parse(text, Transport::HttpsOnly);
            assert!(address.is_err(), "{text}");
        }
        for (text, transport) in [
            ("http://localhost:3000", Transport::HttpsOnly),
            ("http://192.0.2.7:3000", Transport::HttpAllowed),
        ] {
            assert!(PublicAddress::parse(text, transport).is_ok(), "{text}");
        }
    }
}
