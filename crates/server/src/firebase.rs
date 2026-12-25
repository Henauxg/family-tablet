//! Firebase Cloud Messaging, which wakes the Android app when a call rings.

use std::time::Duration;

use anyhow::{Context, bail, ensure};
use family_tablet_model::FirebaseOptions;
use jiff::{SignedDuration, Timestamp};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

const MESSAGING: &str = "https://fcm.googleapis.com";
const SCOPE: &str = "https://www.googleapis.com/auth/firebase.messaging";
const GRANT_TYPE: &str = "urn:ietf:params:oauth:grant-type:jwt-bearer";
/// The application ID in `android/app/build.gradle.kts`.
const ANDROID_PACKAGE: &str = "app.familytablet";
const MAX_WAIT: Duration = Duration::from_secs(8);
/// The longest that Google accepts.
const ASSERTION_LIFETIME: SignedDuration = SignedDuration::from_hours(1);
/// An access is renewed this long before it ends.
const RENEWAL_MARGIN: SignedDuration = SignedDuration::from_mins(5);

pub struct Firebase {
    client: Client,
    address: String,
    account: ServiceAccount,
    key: EncodingKey,
    options: FirebaseOptions,
    access: Mutex<Option<Access>>,
}

/// The file that lets the server send messages, as Firebase gives it.
#[derive(Deserialize)]
struct ServiceAccount {
    project_id: String,
    client_email: String,
    private_key: String,
    token_uri: String,
}

struct Access {
    token: String,
    renew_at: Timestamp,
}

/// What a phone is told. Google reads it, so it names nobody.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum PhoneMessage {
    Ring(RingingCall),
    Stop(RingingCall),
    /// Rings without a call.
    Test,
}

/// The numbers are texts, the only values that Firebase takes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RingingCall {
    pub call: String,
    pub tablet: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Sent,
    /// The app is gone from the phone, or has another ID.
    UnknownPhone,
}

impl Firebase {
    /// Reads the service account's key, and the `google-services.json` of the Android app.
    pub fn try_new(account: &str, android_app: &str) -> anyhow::Result<Self> {
        Self::try_at(MESSAGING, account, android_app)
    }

    pub fn try_at(address: &str, account: &str, android_app: &str) -> anyhow::Result<Self> {
        let account: ServiceAccount =
            serde_json::from_str(account).context("the service account's file is not valid")?;
        let options = read_options(android_app)?;
        ensure!(
            options.project_id == account.project_id,
            "the two files are from different Firebase projects"
        );
        let key = EncodingKey::from_rsa_pem(account.private_key.as_bytes())
            .context("the service account's key is not valid")?;
        Ok(Self {
            client: Client::builder().timeout(MAX_WAIT).build()?,
            address: address.to_owned(),
            account,
            key,
            options,
            access: Mutex::default(),
        })
    }

    /// What the Android app connects to Firebase with.
    pub fn options(&self) -> &FirebaseOptions {
        &self.options
    }

    /// Sends at once, or not at all: a call that is over must not ring later.
    pub async fn send(
        &self,
        installation_id: &str,
        message: &PhoneMessage,
        lifetime: Duration,
    ) -> anyhow::Result<Delivery> {
        #[derive(Serialize)]
        struct Request<'a> {
            message: Message<'a>,
        }
        #[derive(Serialize)]
        struct Message<'a> {
            fid: &'a str,
            data: &'a PhoneMessage,
            android: Android,
        }
        #[derive(Serialize)]
        struct Android {
            priority: &'static str,
            ttl: String,
        }

        let url = format!(
            "{}/v1/projects/{}/messages:send",
            self.address, self.account.project_id
        );
        let request = Request {
            message: Message {
                fid: installation_id,
                data: message,
                android: Android {
                    priority: "HIGH",
                    ttl: format!("{}s", lifetime.as_secs()),
                },
            },
        };
        let answer = self
            .client
            .post(url)
            .bearer_auth(self.access_token().await?)
            .json(&request)
            .send()
            .await?;
        let status = answer.status();
        if status.is_success() {
            return Ok(Delivery::Sent);
        }
        let explanation = answer.text().await?;
        // A project that does not exist has the same status.
        if status == StatusCode::NOT_FOUND && explanation.contains("UNREGISTERED") {
            return Ok(Delivery::UnknownPhone);
        }
        bail!("Firebase answered {status}: {explanation}")
    }

    async fn access_token(&self) -> anyhow::Result<String> {
        #[derive(Serialize)]
        struct Claims<'a> {
            iss: &'a str,
            scope: &'a str,
            aud: &'a str,
            iat: i64,
            exp: i64,
        }
        #[derive(Deserialize)]
        struct Answer {
            access_token: String,
            expires_in: u32,
        }

        let mut access = self.access.lock().await;
        let now = Timestamp::now();
        if let Some(access) = access.as_ref().filter(|access| now < access.renew_at) {
            return Ok(access.token.clone());
        }
        let claims = Claims {
            iss: &self.account.client_email,
            scope: SCOPE,
            aud: &self.account.token_uri,
            iat: now.as_second(),
            exp: (now + ASSERTION_LIFETIME).as_second(),
        };
        let assertion = jsonwebtoken::encode(&Header::new(Algorithm::RS256), &claims, &self.key)?;
        let answer = self
            .client
            .post(&self.account.token_uri)
            .form(&[("grant_type", GRANT_TYPE), ("assertion", &assertion)])
            .send()
            .await?
            .error_for_status()
            .context("Google refused the service account")?;
        let answer: Answer = answer.json().await?;
        let renew_at = now + SignedDuration::from_secs(answer.expires_in.into()) - RENEWAL_MARGIN;
        *access = Some(Access {
            token: answer.access_token.clone(),
            renew_at,
        });
        Ok(answer.access_token)
    }
}

fn read_options(android_app: &str) -> anyhow::Result<FirebaseOptions> {
    #[derive(Deserialize)]
    struct File {
        project_info: ProjectInfo,
        client: Vec<App>,
    }
    #[derive(Deserialize)]
    struct ProjectInfo {
        project_number: String,
        project_id: String,
    }
    #[derive(Deserialize)]
    struct App {
        client_info: AppInfo,
        api_key: Vec<ApiKey>,
    }
    #[derive(Deserialize)]
    struct AppInfo {
        mobilesdk_app_id: String,
        android_client_info: AndroidInfo,
    }
    #[derive(Deserialize)]
    struct AndroidInfo {
        package_name: String,
    }
    #[derive(Deserialize)]
    struct ApiKey {
        current_key: String,
    }

    let file: File =
        serde_json::from_str(android_app).context("`google-services.json` is not valid")?;
    let app = file
        .client
        .into_iter()
        .find(|app| app.client_info.android_client_info.package_name == ANDROID_PACKAGE)
        .with_context(|| format!("`google-services.json` has no app `{ANDROID_PACKAGE}`"))?;
    let api_key = app.api_key.into_iter().next();
    Ok(FirebaseOptions {
        project_id: file.project_info.project_id,
        app_id: app.client_info.mobilesdk_app_id,
        api_key: api_key
            .context("`google-services.json` has no key")?
            .current_key,
        sender_id: file.project_info.project_number,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_firebase::{self, FakeFirebase, REMOVED_PHONE};
    use serde_json::json;

    const LIFETIME: Duration = Duration::from_secs(45);

    #[tokio::test]
    async fn a_message_is_urgent_and_names_nobody() {
        let mut fake = FakeFirebase::start().await;
        let message = PhoneMessage::Ring(RingingCall {
            call: "7".to_owned(),
            tablet: "1".to_owned(),
        });
        let sent = fake.firebase.send("phone", &message, LIFETIME).await;
        assert_eq!(sent.unwrap(), Delivery::Sent);
        let expected = json!({ "message": {
            "fid": "phone",
            "data": { "kind": "ring", "call": "7", "tablet": "1" },
            "android": { "priority": "HIGH", "ttl": "45s" },
        } });
        assert_eq!(fake.messages.recv().await.unwrap(), expected);

        let sent = fake.firebase.send(REMOVED_PHONE, &message, LIFETIME).await;
        assert_eq!(sent.unwrap(), Delivery::UnknownPhone);
        assert!(fake.accesses.try_recv().is_ok());
        assert!(fake.accesses.try_recv().is_err(), "the access is kept");
    }

    #[test]
    fn the_files_must_go_together() {
        let account = fake_firebase::account("http://localhost");
        let options = Firebase::try_new(&account, &fake_firebase::android_app("family"))
            .unwrap()
            .options;
        let expected = FirebaseOptions {
            project_id: "family".to_owned(),
            app_id: "ours".to_owned(),
            api_key: "key of ours".to_owned(),
            sender_id: "123".to_owned(),
        };
        assert_eq!(options, expected);
        assert!(Firebase::try_new(&account, &fake_firebase::android_app("other")).is_err());
        assert!(Firebase::try_new(&account, "{}").is_err());
    }
}
