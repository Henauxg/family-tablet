use std::path::Path;

use axum::http::{HeaderValue, header};
use axum::{Router, middleware, routing};
use family_tablet_model::paths;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::app::App;
use crate::routes::{events, pages, session, tablet, tablets};
use crate::{same_origin, security_headers};

const HEALTH: &str = "/health";

pub fn router(app: App, web_folder: &Path) -> Router {
    let transport = app.transport;
    let no_store = HeaderValue::from_static("no-store");
    let api = Router::new()
        .route(HEALTH, routing::get(async || "ok"))
        .route(
            paths::SESSION,
            routing::get(session::show)
                .post(session::sign_in)
                .delete(session::sign_out),
        )
        .route(paths::EVENTS, routing::get(events::list).post(events::add))
        .route(
            &format!("{}/{{id}}", paths::EVENTS),
            routing::put(events::update).delete(events::remove),
        )
        .route(paths::TABLETS, routing::get(tablets::list))
        .route(
            &format!("{}/{{id}}", paths::TABLETS),
            routing::delete(tablets::remove),
        )
        .route(paths::PAIRING_CODE, routing::post(tablets::create_code))
        .route(paths::PAIRING, routing::post(tablet::pair))
        .route(paths::TABLET_STATE, routing::get(tablet::state))
        .route(paths::TABLET_SOCKET, routing::get(tablet::socket))
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            no_store,
        ))
        .with_state(app);
    let router = api
        .merge(pages::router(web_folder))
        .layer(middleware::from_fn(same_origin::check));
    security_headers::add_to(router, transport)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{self, Body};
    use axum::http::{Method, Request, Response, StatusCode};
    use family_tablet_model::{Event, PairingCode, Tablet, TabletState};
    use tempfile::TempDir;
    use tower::ServiceExt;

    use crate::config::Transport;
    use crate::password;
    use crate::store::Store;

    const PASSWORD: &str = "four random words here";
    const SIGN_IN: &str = r#"{"name":"marie","password":"four random words here"}"#;
    const EVENT: &str = r#"{"text":"Bonjour","time":"2999-12-22T15:00:00","display":{"appears_at":"2999-12-22T12:00:00","disappears_at":"2999-12-22T17:00:00"}}"#;
    const OWN_ORIGIN: &str = "https://tablet.example";

    struct Server {
        router: Router,
        _folder: TempDir,
    }

    impl Server {
        async fn start() -> Self {
            let folder = TempDir::new().unwrap();
            let store = Store::open(&folder.path().join("test.db")).await.unwrap();
            store
                .add_member("Marie", &password::hash(PASSWORD).unwrap())
                .await
                .unwrap();
            let app = App::try_new(store, Transport::HttpsOnly).unwrap();
            Self {
                router: router(app, folder.path()),
                _folder: folder,
            }
        }

        async fn send(
            &self,
            method: Method,
            path: &str,
            cookie: &str,
            origin: &str,
            body: &str,
        ) -> Response<Body> {
            let request = Request::builder()
                .method(method)
                .uri(path)
                .header(header::HOST, "tablet.example")
                .header(header::ORIGIN, origin)
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_owned()))
                .unwrap();
            self.router.clone().oneshot(request).await.unwrap()
        }

        async fn status(&self, method: Method, path: &str, cookie: &str, body: &str) -> StatusCode {
            self.send(method, path, cookie, OWN_ORIGIN, body)
                .await
                .status()
        }

        async fn json<T: serde::de::DeserializeOwned>(&self, path: &str, cookie: &str) -> T {
            read(self.send(Method::GET, path, cookie, OWN_ORIGIN, "").await).await
        }

        async fn sign_in(&self) -> String {
            cookie(
                &self
                    .send(Method::POST, paths::SESSION, "", OWN_ORIGIN, SIGN_IN)
                    .await,
            )
        }

        /// Asks for a code and connects a tablet with it.
        async fn pair(&self, member: &str) -> (String, String) {
            let answer = self
                .send(Method::POST, paths::PAIRING_CODE, member, OWN_ORIGIN, "")
                .await;
            let code: PairingCode = read(answer).await;
            let body = serde_json::to_string(&code).unwrap();
            let answer = self
                .send(Method::POST, paths::PAIRING, "", OWN_ORIGIN, &body)
                .await;
            assert_eq!(answer.status(), StatusCode::NO_CONTENT);
            (cookie(&answer), body)
        }
    }

    async fn read<T: serde::de::DeserializeOwned>(answer: Response<Body>) -> T {
        assert!(answer.status().is_success(), "{}", answer.status());
        let bytes = body::to_bytes(answer.into_body(), 1 << 20).await.unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    fn cookie(answer: &Response<Body>) -> String {
        let cookie = answer
            .headers()
            .get(header::SET_COOKIE)
            .unwrap()
            .to_str()
            .unwrap();
        for part in ["HttpOnly", "Secure", "SameSite=Strict", "Path=/"] {
            assert!(cookie.contains(part), "{part} is missing from {cookie}");
        }
        cookie.split(';').next().unwrap().to_owned()
    }

    #[tokio::test]
    async fn nothing_private_is_open_to_strangers() {
        let server = Server::start().await;
        let requests = [
            (Method::GET, paths::SESSION.to_owned(), ""),
            (Method::GET, paths::EVENTS.to_owned(), ""),
            (Method::POST, paths::EVENTS.to_owned(), EVENT),
            (Method::PUT, format!("{}/1", paths::EVENTS), EVENT),
            (Method::DELETE, format!("{}/1", paths::EVENTS), ""),
            (Method::GET, paths::TABLETS.to_owned(), ""),
            (Method::DELETE, format!("{}/1", paths::TABLETS), ""),
            (Method::POST, paths::PAIRING_CODE.to_owned(), ""),
            (Method::GET, paths::TABLET_STATE.to_owned(), ""),
        ];
        for (method, path, body) in requests {
            for cookie in ["", "__Host-member=guess; __Host-tablet=guess"] {
                let status = server.status(method.clone(), &path, cookie, body).await;
                assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {path}");
            }
        }
    }

    #[tokio::test]
    async fn a_member_signs_in_then_out() {
        let server = Server::start().await;
        let wrong = SIGN_IN.replace("four", "five");
        let status = server
            .status(Method::POST, paths::SESSION, "", &wrong)
            .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);

        let member = server.sign_in().await;
        assert_eq!(
            server
                .status(Method::GET, paths::SESSION, &member, "")
                .await,
            StatusCode::OK
        );
        server
            .status(Method::DELETE, paths::SESSION, &member, "")
            .await;
        let status = server
            .status(Method::GET, paths::SESSION, &member, "")
            .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn guessing_a_password_is_stopped() {
        let server = Server::start().await;
        let wrong = SIGN_IN.replace("four", "five");
        for _ in 0..10 {
            let status = server
                .status(Method::POST, paths::SESSION, "", &wrong)
                .await;
            assert_eq!(status, StatusCode::UNAUTHORIZED);
        }
        let status = server
            .status(Method::POST, paths::SESSION, "", SIGN_IN)
            .await;
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    }

    #[tokio::test]
    async fn another_site_cannot_change_anything() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        for origin in ["https://evil.example", "null", ""] {
            let answer = server
                .send(Method::POST, paths::EVENTS, &member, origin, EVENT)
                .await;
            assert_eq!(answer.status(), StatusCode::FORBIDDEN, "from `{origin}`");
        }
    }

    #[tokio::test]
    async fn events_are_added_changed_and_removed() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let status = server
            .status(Method::POST, paths::EVENTS, &member, EVENT)
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let events: Vec<Event> = server.json(paths::EVENTS, &member).await;
        let event = events.first().unwrap();
        assert_eq!(
            (event.author.as_str(), event.draft.text.as_str()),
            ("Marie", "Bonjour")
        );

        let path = format!("{}/{}", paths::EVENTS, event.id.get());
        let changed = EVENT.replace("Bonjour", "Bonsoir");
        let status = server.status(Method::PUT, &path, &member, &changed).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let events: Vec<Event> = server.json(paths::EVENTS, &member).await;
        assert_eq!(events.first().unwrap().draft.text.as_str(), "Bonsoir");

        let status = server.status(Method::DELETE, &path, &member, "").await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let status = server.status(Method::DELETE, &path, &member, "").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn an_invalid_event_is_refused() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        for invalid in [
            EVENT.replace("Bonjour", " "),
            EVENT.replace("22T17", "22T11"),
        ] {
            let status = server
                .status(Method::POST, paths::EVENTS, &member, &invalid)
                .await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        }
    }

    #[tokio::test]
    async fn a_tablet_connects_once_per_code_until_it_is_removed() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        server
            .status(Method::POST, paths::EVENTS, &member, EVENT)
            .await;
        let (tablet, code) = server.pair(&member).await;

        let state: TabletState = server.json(paths::TABLET_STATE, &tablet).await;
        assert_eq!(state.events.len(), 1);
        let status = server.status(Method::POST, paths::PAIRING, "", &code).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "a code works once");
        let status = server.status(Method::GET, paths::EVENTS, &tablet, "").await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "a tablet is not a member");

        let tablets: Vec<Tablet> = server.json(paths::TABLETS, &member).await;
        let path = format!("{}/{}", paths::TABLETS, tablets.first().unwrap().id.get());
        server.status(Method::DELETE, &path, &member, "").await;
        let status = server
            .status(Method::GET, paths::TABLET_STATE, &tablet, "")
            .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn answers_carry_the_security_headers() {
        let server = Server::start().await;
        let answer = server.send(Method::GET, HEALTH, "", OWN_ORIGIN, "").await;
        for name in [
            header::CONTENT_SECURITY_POLICY,
            header::STRICT_TRANSPORT_SECURITY,
            header::X_CONTENT_TYPE_OPTIONS,
        ] {
            assert!(answer.headers().contains_key(&name), "{name} is missing");
        }
    }
}
