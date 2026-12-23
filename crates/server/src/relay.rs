use std::time::Duration;

use anyhow::Context;
use family_tablet_model::IceServer;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use tokio::time::Instant;

const CLOUDFLARE: &str = "https://rtc.live.cloudflare.com";
/// The relay cuts a call whose password ends.
const PASSWORD_LIFETIME: Duration = Duration::from_secs(3 * 60 * 60);
/// Twenty answered calls, with two sides each. Cloudflare bills what goes past its free allowance,
/// and has no limit to set.
const MAX_PASSWORDS: u32 = 40;
const WINDOW: Duration = Duration::from_secs(24 * 60 * 60);
/// The two sides wait for it, once the call is answered.
const MAX_WAIT: Duration = Duration::from_secs(4);

/// What makes passwords for Cloudflare's relay. It stays on the server.
#[derive(Clone)]
pub struct RelayKey {
    pub id: String,
    pub secret: String,
}

/// The relay that carries a call when the two sides cannot reach each other. The call stays
/// encrypted from one side to the other.
pub struct Relay {
    client: Client,
    key: RelayKey,
    address: String,
    allowance: Mutex<Allowance>,
}

/// Counts the passwords of a day. A restart of the server starts a new day.
struct Allowance {
    start: Instant,
    passwords: u32,
}

#[derive(Serialize)]
struct PasswordRequest {
    ttl: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PasswordAnswer {
    ice_servers: Vec<IceServer>,
}

impl Relay {
    pub fn try_new(key: RelayKey) -> anyhow::Result<Self> {
        Self::try_at(CLOUDFLARE, key)
    }

    fn try_at(address: &str, key: RelayKey) -> anyhow::Result<Self> {
        Ok(Self {
            client: Client::builder().timeout(MAX_WAIT).build()?,
            key,
            address: address.to_owned(),
            allowance: Mutex::new(Allowance::new()),
        })
    }

    /// The relay's addresses, with a new password for one side of a call.
    pub async fn servers(&self) -> anyhow::Result<Vec<IceServer>> {
        anyhow::ensure!(
            self.allowance.lock().await.try_take(),
            "the {MAX_PASSWORDS} passwords of the day are used"
        );
        let url = format!(
            "{}/v1/turn/keys/{}/credentials/generate-ice-servers",
            self.address, self.key.id
        );
        let answer = self
            .client
            .post(url)
            .bearer_auth(&self.key.secret)
            .json(&PasswordRequest {
                ttl: PASSWORD_LIFETIME.as_secs(),
            })
            .send()
            .await?
            .error_for_status()?;
        let answer: PasswordAnswer = answer.json().await.context("the answer is not known")?;
        Ok(answer.ice_servers)
    }
}

impl Allowance {
    fn new() -> Self {
        Self {
            start: Instant::now(),
            passwords: 0,
        }
    }

    /// Counts a password, and says whether it may be made.
    fn try_take(&mut self) -> bool {
        if self.start.elapsed() >= WINDOW {
            *self = Self::new();
        }
        self.passwords = self.passwords.saturating_add(1);
        self.passwords <= MAX_PASSWORDS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::{HeaderMap, StatusCode, header};
    use axum::{Json, Router, routing};
    use serde_json::{Value, json};
    use tokio::net::TcpListener;
    use tokio::time;

    async fn generate(headers: HeaderMap, Json(body): Json<Value>) -> (StatusCode, Json<Value>) {
        if headers.get(header::AUTHORIZATION).unwrap() != "Bearer secret" {
            return (StatusCode::UNAUTHORIZED, Json(Value::Null));
        }
        assert_eq!(body, json!({ "ttl": 10_800 }));
        let servers = json!({ "iceServers": [
            { "urls": ["stun:stun.cloudflare.com:3478"] },
            { "urls": ["turn:turn.cloudflare.com:3478?transport=udp"], "username": "u", "credential": "p" },
        ] });
        (StatusCode::CREATED, Json(servers))
    }

    #[tokio::test(start_paused = true)]
    async fn passwords_run_out_until_the_next_day() {
        let mut allowance = Allowance::new();
        for _ in 0..MAX_PASSWORDS {
            assert!(allowance.try_take());
        }
        assert!(!allowance.try_take());

        time::advance(WINDOW).await;
        assert!(allowance.try_take());
    }

    #[tokio::test]
    async fn each_call_gets_a_password() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let path = "/v1/turn/keys/key/credentials/generate-ice-servers";
        let router = Router::new().route(path, routing::post(generate));
        tokio::spawn(axum::serve(listener, router).into_future());

        let relay = |secret: &str| {
            let key = RelayKey {
                id: "key".to_owned(),
                secret: secret.to_owned(),
            };
            Relay::try_at(&address, key).unwrap()
        };
        let servers = relay("secret").servers().await.unwrap();
        assert_eq!(servers.len(), 2);
        assert_eq!(servers.first().unwrap().username, None);
        assert_eq!(servers.last().unwrap().credential.as_deref(), Some("p"));
        assert!(relay("wrong").servers().await.is_err());
    }
}
