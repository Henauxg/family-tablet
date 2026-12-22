//! Phone calls through Twilio: the tablet's page carries the sound, and Twilio asks this server
//! which number to dial.

use anyhow::{Context, bail, ensure};
use base64::Engine;
use base64::prelude::{BASE64_STANDARD, BASE64_URL_SAFE_NO_PAD};
use chrono::{DateTime, TimeDelta, Utc};
use family_tablet_model::{PhoneNumber, TabletId, paths};
use hmac::{Hmac, KeyInit, Mac};
use serde_json::json;
use sha1::Sha1;
use sha2::Sha256;

use crate::secret;

const ACCOUNT_SID: &str = "FAMILY_TABLET_TWILIO_ACCOUNT_SID";
const AUTH_TOKEN: &str = "FAMILY_TABLET_TWILIO_AUTH_TOKEN";
const API_KEY_SID: &str = "FAMILY_TABLET_TWILIO_API_KEY_SID";
const API_KEY_SECRET: &str = "FAMILY_TABLET_TWILIO_API_KEY_SECRET";
const APP_SID: &str = "FAMILY_TABLET_TWILIO_APP_SID";
const CALLER_ID: &str = "FAMILY_TABLET_TWILIO_CALLER_ID";
const VARIABLES: [&str; 6] = [
    ACCOUNT_SID,
    AUTH_TOKEN,
    API_KEY_SID,
    API_KEY_SECRET,
    APP_SID,
    CALLER_ID,
];
/// The address the server has on the internet, such as `https://tablet.example`.
const PUBLIC_URL: &str = "FAMILY_TABLET_PUBLIC_URL";

const HEADER: &str = r#"{"alg":"HS256","cty":"twilio-fpa;v=1","typ":"JWT"}"#;
const IDENTITY_PREFIX: &str = "tablet_";
const CLIENT_PREFIX: &str = "client:";
/// A forgotten call must not cost a night of minutes.
const MAX_CALL_SECONDS: u32 = 60 * 60;
const MAX_RINGING_SECONDS: u32 = 45;
/// Covers the longest call, so the page never needs a second token.
const TOKEN_LIFETIME: TimeDelta = TimeDelta::hours(2);

/// Ends the call before it is answered.
pub const REFUSAL: &str = r#"<?xml version="1.0" encoding="UTF-8"?><Response><Reject/></Response>"#;

/// The family's Twilio account.
pub struct Twilio {
    account_sid: String,
    auth_token: String,
    api_key_sid: String,
    api_key_secret: String,
    app_sid: String,
    /// The number that the contacts see.
    caller_id: PhoneNumber,
    webhook_url: String,
}

impl Twilio {
    /// Reads the variables. Without any, there are no calls.
    pub fn from_variables(read: impl Fn(&str) -> Option<String>) -> anyhow::Result<Option<Self>> {
        let read = |name: &str| read(name).filter(|value| !value.is_empty());
        if VARIABLES.iter().all(|name| read(name).is_none()) {
            return Ok(None);
        }
        let required = |name: &str| read(name).with_context(|| format!("calls also need `{name}`"));
        let sid = |name: &str, prefix: &str| {
            let sid = required(name)?;
            ensure!(
                sid.starts_with(prefix),
                "`{name}` must start with `{prefix}`"
            );
            Ok(sid)
        };
        let caller_id = PhoneNumber::try_new(&required(CALLER_ID)?)
            .with_context(|| format!("`{CALLER_ID}` is wrong"))?;
        let public_url = required(PUBLIC_URL)?;
        if !public_url.starts_with("https://") {
            bail!("`{PUBLIC_URL}` must start with `https://`");
        }
        Ok(Some(Self {
            account_sid: sid(ACCOUNT_SID, "AC")?,
            auth_token: required(AUTH_TOKEN)?,
            api_key_sid: sid(API_KEY_SID, "SK")?,
            api_key_secret: required(API_KEY_SECRET)?,
            app_sid: sid(APP_SID, "AP")?,
            caller_id,
            webhook_url: format!(
                "{}{}",
                public_url.trim_end_matches('/'),
                paths::CALL_WEBHOOK
            ),
        }))
    }

    /// Lets the tablet's page place calls, and only through this server's webhook.
    pub fn token(&self, tablet: TabletId, now: DateTime<Utc>) -> anyhow::Result<String> {
        let claims = json!({
            "jti": format!("{}-{}", self.api_key_sid, secret::random_token()?),
            "iss": self.api_key_sid,
            "sub": self.account_sid,
            "exp": (now + TOKEN_LIFETIME).timestamp(),
            "grants": {
                "identity": format!("{IDENTITY_PREFIX}{}", tablet.get()),
                "voice": { "outgoing": { "application_sid": self.app_sid } },
            },
        });
        let header = BASE64_URL_SAFE_NO_PAD.encode(HEADER);
        let claims = BASE64_URL_SAFE_NO_PAD.encode(claims.to_string());
        let signed = format!("{header}.{claims}");
        let mut mac = Hmac::<Sha256>::new_from_slice(self.api_key_secret.as_bytes())?;
        mac.update(signed.as_bytes());
        let signature = BASE64_URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
        Ok(format!("{signed}.{signature}"))
    }

    /// Whether a request to the webhook comes from Twilio, by its `X-Twilio-Signature`.
    pub fn has_signed(&self, signature: &str, parameters: &[(String, String)]) -> bool {
        is_signature(&self.auth_token, &self.webhook_url, parameters, signature)
    }

    /// Tells Twilio to dial `number`. The page hears the call as answered only once it is.
    pub fn dial(&self, number: &PhoneNumber) -> String {
        // Neither number needs escaping: they hold `+` and digits only.
        let (caller_id, number) = (self.caller_id.as_str(), number.as_str());
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><Response><Dial callerId="{caller_id}" answerOnBridge="true" timeout="{MAX_RINGING_SECONDS}" timeLimit="{MAX_CALL_SECONDS}"><Number>{number}</Number></Dial></Response>"#
        )
    }
}

/// The tablet that a call comes from, by the `From` that Twilio gives.
pub fn calling_tablet(from: &str) -> Option<TabletId> {
    let id = from
        .strip_prefix(CLIENT_PREFIX)?
        .strip_prefix(IDENTITY_PREFIX)?;
    id.parse().ok().map(TabletId::new)
}

/// Twilio signs the address followed by each parameter's name and value, sorted by name.
fn is_signature(
    auth_token: &str,
    url: &str,
    parameters: &[(String, String)],
    signature: &str,
) -> bool {
    let Ok(signature) = BASE64_STANDARD.decode(signature) else {
        return false;
    };
    let Ok(mut mac) = Hmac::<Sha1>::new_from_slice(auth_token.as_bytes()) else {
        return false;
    };
    let mut sorted: Vec<_> = parameters.iter().collect();
    sorted.sort();
    mac.update(url.as_bytes());
    for (name, value) in sorted {
        mac.update(name.as_bytes());
        mac.update(value.as_bytes());
    }
    mac.verify_slice(&signature).is_ok()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use serde_json::Value;

    pub const WEBHOOK_URL: &str = "https://tablet.example/api/twilio/voice";
    const TOKEN: &str = "auth-token";

    fn variable(name: &str) -> Option<String> {
        let value = match name {
            ACCOUNT_SID => "AC1",
            AUTH_TOKEN => TOKEN,
            API_KEY_SID => "SK1",
            API_KEY_SECRET => "key-secret",
            APP_SID => "AP1",
            CALLER_ID => "01 23 45 67 89",
            PUBLIC_URL => "https://tablet.example/",
            _ => return None,
        };
        Some(value.to_owned())
    }

    pub fn account() -> Twilio {
        Twilio::from_variables(variable).unwrap().unwrap()
    }

    /// Signs as Twilio does.
    pub fn signature(parameters: &[(&str, &str)]) -> String {
        let mut sorted = parameters.to_vec();
        sorted.sort_unstable();
        let mut mac = Hmac::<Sha1>::new_from_slice(TOKEN.as_bytes()).unwrap();
        mac.update(WEBHOOK_URL.as_bytes());
        for (name, value) in sorted {
            mac.update(name.as_bytes());
            mac.update(value.as_bytes());
        }
        BASE64_STANDARD.encode(mac.finalize().into_bytes())
    }

    #[test]
    fn the_signature_is_the_one_of_twilios_documentation() {
        let url = "https://mycompany.com/myapp.php?foo=1&bar=2";
        let parameters = [
            ("CallSid", "CA1234567890ABCDE"),
            ("Digits", "1234"),
            ("From", "+14158675309"),
            ("To", "+18005551212"),
            ("Caller", "+14158675309"),
        ]
        .map(|(name, value)| (name.to_owned(), value.to_owned()));
        let expected = "RSOYDt4T1cUTdK1PDd93/VVr8B8=";
        assert!(is_signature("12345", url, &parameters, expected));
        assert!(!is_signature("12346", url, &parameters, expected));
        assert!(!is_signature("12345", url, &parameters[1..], expected));
        assert!(!is_signature("12345", url, &parameters, "not base64!"));
    }

    #[test]
    fn a_token_allows_calls_through_the_familys_application_only() {
        let now = DateTime::from_timestamp(1_800_000_000, 0).unwrap();
        let token = account().token(TabletId::new(7), now).unwrap();
        let parts: Vec<&str> = token.split('.').collect();
        let [header, claims, signature] = parts.as_slice() else {
            panic!("a token has three parts");
        };
        let read = |part: &str| -> Value {
            serde_json::from_slice(&BASE64_URL_SAFE_NO_PAD.decode(part).unwrap()).unwrap()
        };
        assert_eq!(read(header)["cty"], "twilio-fpa;v=1");
        let claims_read = read(claims);
        assert_eq!(
            (&claims_read["iss"], &claims_read["sub"]),
            (&json!("SK1"), &json!("AC1"))
        );
        assert_eq!(claims_read["exp"], 1_800_007_200);
        let grants = json!({
            "identity": "tablet_7",
            "voice": { "outgoing": { "application_sid": "AP1" } },
        });
        assert_eq!(claims_read["grants"], grants);

        let mut mac = Hmac::<Sha256>::new_from_slice(b"key-secret").unwrap();
        mac.update(format!("{header}.{claims}").as_bytes());
        let signature = BASE64_URL_SAFE_NO_PAD.decode(signature).unwrap();
        assert!(mac.verify_slice(&signature).is_ok());
    }

    #[test]
    fn a_partial_account_is_an_error_and_none_means_no_calls() {
        assert!(Twilio::from_variables(|_| None).unwrap().is_none());
        for missing in VARIABLES.into_iter().chain([PUBLIC_URL]) {
            let read = |name: &str| variable(name).filter(|_| name != missing);
            let error = Twilio::from_variables(read).err().unwrap();
            assert!(error.to_string().contains(missing), "{missing}: {error}");
        }
        let swapped = |name: &str| match name {
            ACCOUNT_SID => Some("SK1".to_owned()),
            _ => variable(name),
        };
        assert!(Twilio::from_variables(swapped).is_err());
    }

    #[test]
    fn the_calling_tablet_is_read_from_its_identity() {
        assert_eq!(calling_tablet("client:tablet_7"), Some(TabletId::new(7)));
        for other in [
            "client:marie",
            "tablet_7",
            "+33612345678",
            "client:tablet_x",
        ] {
            assert_eq!(calling_tablet(other), None, "{other}");
        }
    }
}
