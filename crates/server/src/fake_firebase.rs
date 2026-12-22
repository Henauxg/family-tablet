//! Firebase's two addresses, for the tests.

use axum::extract::{Form, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::{Json, Router, routing};
use rsa::RsaPrivateKey;
use rsa::pkcs8::{EncodePrivateKey, LineEnding};
use serde_json::{Value, json};
use std::collections::HashMap;
use tokio::net::TcpListener;
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

use crate::firebase::Firebase;

/// A phone from which the app was removed.
pub const REMOVED_PHONE: &str = "removed";

pub struct FakeFirebase {
    pub firebase: Firebase,
    /// Each message that Firebase received.
    pub messages: UnboundedReceiver<Value>,
    /// Each access that Google gave.
    pub accesses: UnboundedReceiver<()>,
}

#[derive(Clone)]
struct Log {
    messages: UnboundedSender<Value>,
    accesses: UnboundedSender<()>,
}

impl FakeFirebase {
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let (message_log, messages) = mpsc::unbounded_channel();
        let (access_log, accesses) = mpsc::unbounded_channel();
        let router = Router::new()
            .route("/token", routing::post(give_access))
            .route("/v1/projects/family/messages:send", routing::post(take))
            .with_state(Log {
                messages: message_log,
                accesses: access_log,
            });
        tokio::spawn(axum::serve(listener, router).into_future());
        Self {
            firebase: Firebase::try_at(&address, &account(&address), &android_app("family"))
                .unwrap(),
            messages,
            accesses,
        }
    }
}

/// A service account's file, whose key is made for this test.
pub fn account(address: &str) -> String {
    let key = RsaPrivateKey::new(&mut rsa::rand_core::OsRng, 2048).unwrap();
    let account = json!({
        "type": "service_account",
        "project_id": "family",
        "client_email": "server@family.example",
        "private_key": key.to_pkcs8_pem(LineEnding::LF).unwrap().as_str(),
        "token_uri": format!("{address}/token"),
    });
    account.to_string()
}

pub fn android_app(project: &str) -> String {
    let app = |id: &str, package: &str| {
        json!({
            "client_info": {
                "mobilesdk_app_id": id,
                "android_client_info": { "package_name": package },
            },
            "api_key": [{ "current_key": format!("key of {id}") }],
        })
    };
    let file = json!({
        "project_info": { "project_number": "123", "project_id": project },
        "client": [app("other", "com.example"), app("ours", "app.familytablet")],
    });
    file.to_string()
}

async fn give_access(
    State(log): State<Log>,
    Form(form): Form<HashMap<String, String>>,
) -> Json<Value> {
    let grant_type = "urn:ietf:params:oauth:grant-type:jwt-bearer";
    assert_eq!(form.get("grant_type").unwrap(), grant_type);
    assert_eq!(form.get("assertion").unwrap().split('.').count(), 3);
    log.accesses.send(()).unwrap();
    Json(json!({ "access_token": "access", "expires_in": 3599 }))
}

async fn take(
    State(log): State<Log>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    if headers.get(header::AUTHORIZATION).unwrap() != "Bearer access" {
        return (StatusCode::UNAUTHORIZED, Json(Value::Null));
    }
    let is_removed = body.pointer("/message/fid").unwrap() == REMOVED_PHONE;
    log.messages.send(body).unwrap();
    if is_removed {
        let error = json!({ "error": { "details": [{ "errorCode": "UNREGISTERED" }] } });
        return (StatusCode::NOT_FOUND, Json(error));
    }
    (StatusCode::OK, Json(json!({ "name": "1" })))
}
