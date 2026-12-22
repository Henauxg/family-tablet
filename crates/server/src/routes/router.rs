use std::path::Path;

use axum::extract::DefaultBodyLimit;
use axum::http::{HeaderValue, header};
use axum::{Router, middleware, routing};
use family_tablet_model::paths;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::app::App;
use crate::routes::{
    calls, contacts, events, live, members, pages, phone_calls, photos, session, settings, tablet,
    tablets,
};
use crate::{same_origin, security_headers};

const HEALTH: &str = "/health";

pub fn router(app: App, web_folder: &Path) -> Router {
    let transport = app.transport;
    let no_store = HeaderValue::from_static("no-store");
    // Twilio is another site: its signature replaces the check of the origin.
    let webhook = Router::new()
        .route(paths::CALL_WEBHOOK, routing::post(phone_calls::webhook))
        .with_state(app.clone());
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
        .route(
            paths::PHOTOS,
            routing::get(photos::list)
                .post(photos::add)
                .layer(DefaultBodyLimit::max(photos::MAX_UPLOAD_BYTES)),
        )
        .route(
            &format!("{}/{{id}}", paths::PHOTOS),
            routing::put(photos::set_caption).delete(photos::remove),
        )
        .route(
            &format!("{}/{{id}}/image", paths::PHOTOS),
            routing::get(photos::image),
        )
        .route(
            paths::CONTACTS,
            routing::get(contacts::list).post(contacts::add),
        )
        .route(
            &format!("{}/{{id}}", paths::CONTACTS),
            routing::put(contacts::update).delete(contacts::remove),
        )
        .route(
            &format!("{}/{{id}}/face", paths::CONTACTS),
            routing::get(contacts::face)
                .put(contacts::set_face)
                .layer(DefaultBodyLimit::max(photos::MAX_UPLOAD_BYTES)),
        )
        .route(paths::CALLS, routing::get(calls::ringing))
        .route(
            &format!("{}/{{id}}", paths::CALLS),
            routing::get(calls::answer).delete(calls::decline),
        )
        .route(
            &format!("{}/{{contact}}", paths::TABLET_CALLS),
            routing::get(calls::place),
        )
        .route(paths::MEMBERS, routing::get(members::list))
        .route(paths::PHONE_SERVICE, routing::get(phone_calls::service))
        .route(paths::CALL_TOKEN, routing::post(phone_calls::token))
        .route(
            paths::SETTINGS,
            routing::get(settings::show).put(settings::update),
        )
        .route(paths::LIVE_SOCKET, routing::get(live::socket))
        .route(paths::TABLETS, routing::get(tablets::list))
        .route(
            &format!("{}/{{id}}", paths::TABLETS),
            routing::put(tablets::rename).delete(tablets::remove),
        )
        .route(paths::PAIRING_CODE, routing::post(tablets::create_code))
        .route(paths::PAIRING, routing::post(tablet::pair))
        .route(paths::TABLET_STATE, routing::get(tablet::state))
        .route(paths::TABLET_SOCKET, routing::get(tablet::socket))
        // A photo sets its own.
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CACHE_CONTROL,
            no_store,
        ))
        .with_state(app);
    let router = api
        .merge(pages::router(web_folder))
        .layer(middleware::from_fn(same_origin::check))
        .merge(webhook);
    security_headers::add_to(router, transport)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{self, Body};
    use axum::http::{Method, Request, Response, StatusCode};
    use family_tablet_model::{
        CallCamera, CallSignal, CallToken, CallUpdate, Contact, ContactId, Event, IncomingCall,
        LiveTablet, MAX_CONTACTS, Member, NightCalls, PairingCode, PhoneService, Photo, Tablet,
        TabletReport, TabletState, TabletStatus,
    };
    use futures_util::{SinkExt, StreamExt};
    use image::{ImageFormat, RgbImage};
    use std::io::Cursor;
    use tempfile::TempDir;
    use tokio::net::{TcpListener, TcpStream};
    use tokio_tungstenite::tungstenite::Message;
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;
    use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};
    use tower::ServiceExt;

    use crate::config::Transport;
    use crate::password;
    use crate::photo_folder::PhotoFolder;
    use crate::store::Store;
    use crate::twilio::{self, Twilio};

    const PASSWORD: &str = "four random words here";
    const SIGN_IN: &str = r#"{"name":"marie","password":"four random words here"}"#;
    const EVENT: &str = r#"{"text":"Bonjour","time":"2999-12-22T15:00:00","display":{"appears_at":"2999-12-22T12:00:00","disappears_at":"2999-12-22T17:00:00"}}"#;
    const CONTACT: &str = r#"{"name":"Marie","phone":"06 12 34 56 78"}"#;
    const SETTINGS: &str = r#"{"photo_interval":60,"night_calls":"Hidden","call_camera":"On"}"#;
    const OWN_ORIGIN: &str = "https://tablet.example";

    const REPORT: &str = r#"{"time":"2026-12-22T10:24:00","events":[],"photo":null,"contacts":[],"night_calls":"Allowed","call":null}"#;

    type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

    struct Server {
        router: Router,
        folder: TempDir,
    }

    impl Server {
        async fn start() -> Self {
            Self::start_with(None).await
        }

        async fn start_with(twilio: Option<Twilio>) -> Self {
            let folder = TempDir::new().unwrap();
            let store = Store::open(&folder.path().join("test.db")).await.unwrap();
            store
                .add_member("Marie", &password::hash(PASSWORD).unwrap())
                .await
                .unwrap();
            let photo_folder = PhotoFolder::open(&folder.path().join("photos"))
                .await
                .unwrap();
            let app = App::try_new(store, photo_folder, Transport::HttpsOnly, twilio).unwrap();
            Self {
                router: router(app, folder.path()),
                folder,
            }
        }

        async fn send(
            &self,
            method: Method,
            path: &str,
            cookie: &str,
            origin: &str,
            body: impl Into<Body>,
        ) -> Response<Body> {
            let request = Request::builder()
                .method(method)
                .uri(path)
                .header(header::HOST, "tablet.example")
                .header(header::ORIGIN, origin)
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(body.into())
                .unwrap();
            self.router.clone().oneshot(request).await.unwrap()
        }

        async fn status(&self, method: Method, path: &str, cookie: &str, body: &str) -> StatusCode {
            self.send(method, path, cookie, OWN_ORIGIN, body.to_owned())
                .await
                .status()
        }

        async fn json<T: serde::de::DeserializeOwned>(&self, path: &str, cookie: &str) -> T {
            read(self.send(Method::GET, path, cookie, OWN_ORIGIN, "").await).await
        }

        fn files(&self) -> usize {
            std::fs::read_dir(self.folder.path().join("photos"))
                .unwrap()
                .count()
        }

        async fn call_webhook_or_token(&self, path: &str, cookie: &str) -> StatusCode {
            let request = Request::post(path)
                .header(header::HOST, "tablet.example")
                .header(header::ORIGIN, OWN_ORIGIN)
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::empty())
                .unwrap();
            self.router.clone().oneshot(request).await.unwrap().status()
        }

        /// Asks what to dial as Twilio does, with the right signature unless another is given.
        async fn twilio_asks(
            &self,
            parameters: &[(&str, &str)],
            signature: Option<&str>,
        ) -> (StatusCode, String) {
            let right = twilio::tests::signature(parameters);
            let form: Vec<String> = parameters
                .iter()
                .map(|(name, value)| format!("{name}={}", value.replace('+', "%2B")))
                .collect();
            let request = Request::post(paths::CALL_WEBHOOK)
                .header("x-twilio-signature", signature.unwrap_or(&right))
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(form.join("&")))
                .unwrap();
            let answer = self.router.clone().oneshot(request).await.unwrap();
            let status = answer.status();
            let bytes = body::to_bytes(answer.into_body(), 1 << 20).await.unwrap();
            (status, String::from_utf8(bytes.to_vec()).unwrap())
        }

        /// Opens a socket over a real connection.
        async fn connect(&self, path: &str, cookie: &str) -> Socket {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            tokio::spawn(axum::serve(listener, self.router.clone()).into_future());
            let mut request = format!("ws://{address}{path}")
                .into_client_request()
                .unwrap();
            let headers = request.headers_mut();
            let origin = HeaderValue::from_str(&format!("http://{address}")).unwrap();
            headers.insert(header::ORIGIN, origin);
            headers.insert(header::COOKIE, HeaderValue::from_str(cookie).unwrap());
            tokio_tungstenite::connect_async(request).await.unwrap().0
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
                .send(Method::POST, paths::PAIRING, "", OWN_ORIGIN, body.clone())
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

    /// The only tablet's status in the next message, or `None` once the socket is closed.
    async fn next_status(live: &mut Socket) -> Option<TabletStatus> {
        let Some(Ok(Message::Text(text))) = live.next().await else {
            return None;
        };
        let tablets: Vec<LiveTablet> = serde_json::from_str(&text).unwrap();
        tablets.into_iter().next().map(|tablet| tablet.status)
    }

    /// The next message that is not a heartbeat, or `None` once the socket is closed.
    async fn next_update(call: &mut Socket) -> Option<CallUpdate> {
        loop {
            let Some(Ok(Message::Text(text))) = call.next().await else {
                return None;
            };
            let update = serde_json::from_str(&text).unwrap();
            if update != CallUpdate::Heartbeat {
                return Some(update);
            }
        }
    }

    /// Waits until `count` calls ring, and returns the first.
    async fn wait_for_calls(ringing: &mut Socket, count: usize) -> Option<IncomingCall> {
        loop {
            let Some(Ok(Message::Text(text))) = ringing.next().await else {
                panic!("the page no longer rings");
            };
            let calls: Vec<IncomingCall> = serde_json::from_str(&text).unwrap();
            if calls.len() == count {
                return calls.into_iter().next();
            }
        }
    }

    fn photo_file() -> Vec<u8> {
        let mut file = Cursor::new(Vec::new());
        RgbImage::new(40, 20)
            .write_to(&mut file, ImageFormat::Png)
            .unwrap();
        file.into_inner()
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
            (Method::GET, paths::PHOTOS.to_owned(), ""),
            (Method::POST, paths::PHOTOS.to_owned(), "photo"),
            (Method::PUT, format!("{}/1", paths::PHOTOS), r#""Bonjour""#),
            (Method::DELETE, format!("{}/1", paths::PHOTOS), ""),
            (Method::GET, format!("{}/1/image", paths::PHOTOS), ""),
            (Method::GET, paths::CONTACTS.to_owned(), ""),
            (Method::POST, paths::CONTACTS.to_owned(), CONTACT),
            (Method::PUT, format!("{}/1", paths::CONTACTS), CONTACT),
            (Method::DELETE, format!("{}/1", paths::CONTACTS), ""),
            (Method::GET, format!("{}/1/face", paths::CONTACTS), ""),
            (Method::PUT, format!("{}/1/face", paths::CONTACTS), "photo"),
            (Method::GET, paths::PHONE_SERVICE.to_owned(), ""),
            (Method::GET, paths::MEMBERS.to_owned(), ""),
            (Method::GET, paths::CALLS.to_owned(), ""),
            (Method::GET, format!("{}/1", paths::CALLS), ""),
            (Method::DELETE, format!("{}/1", paths::CALLS), ""),
            (Method::GET, format!("{}/1", paths::TABLET_CALLS), ""),
            (Method::POST, paths::CALL_TOKEN.to_owned(), ""),
            (Method::PUT, format!("{}/1", paths::TABLETS), r#""Salon""#),
            (Method::GET, paths::SETTINGS.to_owned(), ""),
            (Method::PUT, paths::SETTINGS.to_owned(), SETTINGS),
            (Method::GET, paths::LIVE_SOCKET.to_owned(), ""),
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
    async fn a_photo_is_shown_to_the_family_and_its_tablets_until_it_is_removed() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let (tablet, _) = server.pair(&member).await;
        let answer = server
            .send(
                Method::POST,
                paths::PHOTOS,
                &member,
                OWN_ORIGIN,
                photo_file(),
            )
            .await;
        assert_eq!(answer.status(), StatusCode::NO_CONTENT);
        let photos: Vec<Photo> = server.json(paths::PHOTOS, &member).await;
        let path = format!("{}/{}", paths::PHOTOS, photos.first().unwrap().id.get());
        let status = server
            .status(Method::PUT, &path, &member, r#""La mer""#)
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT);

        let state: TabletState = server.json(paths::TABLET_STATE, &tablet).await;
        let photo = state.photos.first().unwrap();
        assert_eq!(photo.caption.as_str(), "La mer");
        let image = paths::photo_image(photo.id);
        for cookie in [&member, &tablet] {
            let answer = server
                .send(Method::GET, &image, cookie, OWN_ORIGIN, "")
                .await;
            assert_eq!(answer.status(), StatusCode::OK);
            let caching = answer.headers().get(header::CACHE_CONTROL).unwrap();
            assert!(caching.to_str().unwrap().starts_with("private"));
        }

        server.status(Method::DELETE, &path, &member, "").await;
        let status = server.status(Method::GET, &image, &member, "").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(server.files(), 0, "no file is left");
    }

    #[tokio::test]
    async fn a_file_that_is_no_photo_is_refused() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let status = server
            .status(Method::POST, paths::PHOTOS, &member, "<svg/>")
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let too_large = vec![0_u8; photos::MAX_UPLOAD_BYTES + 1];
        let answer = server
            .send(Method::POST, paths::PHOTOS, &member, OWN_ORIGIN, too_large)
            .await;
        assert_eq!(answer.status(), StatusCode::PAYLOAD_TOO_LARGE);
        let photos: Vec<Photo> = server.json(paths::PHOTOS, &member).await;
        assert!(photos.is_empty());
    }

    #[tokio::test]
    async fn a_contact_reaches_the_tablet_without_the_number() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let (tablet, _) = server.pair(&member).await;
        let status = server
            .status(Method::POST, paths::CONTACTS, &member, CONTACT)
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let contacts: Vec<Contact> = server.json(paths::CONTACTS, &member).await;
        let contact = contacts.first().unwrap();
        assert_eq!(
            contact.draft.phone.as_ref().unwrap().as_str(),
            "+33612345678"
        );

        let path = format!("{}/{}", paths::CONTACTS, contact.id.get());
        let face = format!("{path}/face");
        let status = server.status(Method::GET, &face, &tablet, "").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        for version in 1..=2 {
            let answer = server
                .send(Method::PUT, &face, &member, OWN_ORIGIN, photo_file())
                .await;
            assert_eq!(answer.status(), StatusCode::NO_CONTENT);
            let answer = server
                .send(Method::GET, paths::TABLET_STATE, &tablet, OWN_ORIGIN, "")
                .await;
            let bytes = body::to_bytes(answer.into_body(), 1 << 20).await.unwrap();
            let text = str::from_utf8(&bytes).unwrap();
            assert!(
                !text.contains("612345678"),
                "the tablet never knows the number"
            );
            let state: TabletState = serde_json::from_str(text).unwrap();
            let card = state.contacts.first().unwrap();
            assert_eq!(card.face.unwrap().get(), version);
            let address = paths::contact_face(card.id, card.face.unwrap());
            assert_eq!(
                server.status(Method::GET, &address, &tablet, "").await,
                StatusCode::OK
            );
            assert_eq!(server.files(), 1, "a new photo replaces the old one");
        }

        let changed = CONTACT.replace("Marie", "Paul");
        let status = server.status(Method::PUT, &path, &member, &changed).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let status = server.status(Method::DELETE, &path, &member, "").await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let contacts: Vec<Contact> = server.json(paths::CONTACTS, &member).await;
        assert!(contacts.is_empty());
        assert_eq!(server.files(), 0);
    }

    #[tokio::test]
    async fn contacts_the_screen_cannot_show_or_call_are_refused() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let special = CONTACT.replace("06 12 34 56 78", "08 99 12 34 56");
        let status = server
            .status(Method::POST, paths::CONTACTS, &member, &special)
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        for _ in 0..MAX_CONTACTS {
            let status = server
                .status(Method::POST, paths::CONTACTS, &member, CONTACT)
                .await;
            assert_eq!(status, StatusCode::NO_CONTENT);
        }
        let status = server
            .status(Method::POST, paths::CONTACTS, &member, CONTACT)
            .await;
        assert_eq!(status, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn a_tablet_calls_the_pages_of_a_contacts_account() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let (tablet, _) = server.pair(&member).await;
        let members: Vec<Member> = server.json(paths::MEMBERS, &member).await;
        let id = members.first().unwrap().id.get();
        let contact = format!(r#"{{"name":"Marie","member":{id},"phone":null}}"#);
        for (path, body) in [
            (paths::CONTACTS, &contact),
            (paths::CONTACTS, &CONTACT.to_owned()),
        ] {
            let status = server.status(Method::POST, path, &member, body).await;
            assert_eq!(status, StatusCode::NO_CONTENT);
        }
        server
            .status(Method::PUT, paths::SETTINGS, &member, SETTINGS)
            .await;
        let to_marie = paths::tablet_call(ContactId::new(1));

        let mut ringing = server.connect(paths::CALLS, &member).await;
        let mut caller = server.connect(&to_marie, &tablet).await;
        let call = wait_for_calls(&mut ringing, 1).await.unwrap();
        let mut answerer = server.connect(&paths::call(call.id), &member).await;
        wait_for_calls(&mut ringing, 0).await;
        for side in [&mut caller, &mut answerer] {
            let update = next_update(side).await;
            assert_eq!(update, Some(CallUpdate::Answered(CallCamera::On)));
        }
        let offer = CallSignal::Offer("offer".to_owned());
        let text = serde_json::to_string(&offer).unwrap();
        caller.send(Message::text(text)).await.unwrap();
        let update = next_update(&mut answerer).await;
        assert_eq!(update, Some(CallUpdate::Signal(offer)));
        answerer.close(None).await.unwrap();
        assert_eq!(next_update(&mut caller).await, None, "it is hung up");

        let mut caller = server.connect(&to_marie, &tablet).await;
        let call = wait_for_calls(&mut ringing, 1).await.unwrap();
        let path = paths::call(call.id);
        let status = server.status(Method::DELETE, &path, &member, "").await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        assert_eq!(next_update(&mut caller).await, Some(CallUpdate::Unanswered));
        let mut late = server.connect(&path, &member).await;
        assert_eq!(next_update(&mut late).await, Some(CallUpdate::Unanswered));

        let caller = server.connect(&to_marie, &tablet).await;
        wait_for_calls(&mut ringing, 1).await;
        drop(caller);
        wait_for_calls(&mut ringing, 0).await;

        let to_phone = paths::tablet_call(ContactId::new(2));
        let mut caller = server.connect(&to_phone, &tablet).await;
        assert_eq!(
            next_update(&mut caller).await,
            Some(CallUpdate::Unreachable)
        );
    }

    #[tokio::test]
    async fn a_contact_without_an_account_is_called_on_their_phone() {
        let server = Server::start_with(Some(twilio::tests::account())).await;
        let member = server.sign_in().await;
        let (tablet, _) = server.pair(&member).await;
        server
            .status(Method::POST, paths::CONTACTS, &member, CONTACT)
            .await;
        let path = paths::tablet_call(ContactId::new(1));
        let mut caller = server.connect(&path, &tablet).await;
        assert_eq!(next_update(&mut caller).await, Some(CallUpdate::UsePhone));
    }

    #[tokio::test]
    async fn without_twilio_no_phone_is_called() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let (tablet, _) = server.pair(&member).await;
        let service: PhoneService = server.json(paths::PHONE_SERVICE, &member).await;
        assert_eq!(service, PhoneService::NotSetUp);
        for (path, cookie) in [
            (paths::CALL_TOKEN, tablet.as_str()),
            (paths::CALL_WEBHOOK, ""),
        ] {
            let status = server.call_webhook_or_token(path, cookie).await;
            assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{path}");
        }
    }

    #[tokio::test]
    async fn twilio_dials_only_a_contact_for_a_connected_tablet() {
        let server = Server::start_with(Some(twilio::tests::account())).await;
        let member = server.sign_in().await;
        let (tablet, _) = server.pair(&member).await;
        server
            .status(Method::POST, paths::CONTACTS, &member, CONTACT)
            .await;
        let answer = server
            .send(Method::POST, paths::CALL_TOKEN, &tablet, OWN_ORIGIN, "")
            .await;
        let CallToken { token } = read(answer).await;
        assert_eq!(token.split('.').count(), 3);

        let dialled = [
            ("From", "client:tablet_1"),
            ("contact", "1"),
            ("CallSid", "CA1"),
        ];
        let (status, text) = server.twilio_asks(&dialled, None).await;
        assert_eq!(status, StatusCode::OK);
        assert!(text.contains(r#"callerId="+33123456789""#), "{text}");
        assert!(text.contains("<Number>+33612345678</Number>"), "{text}");

        for refused in [
            [("From", "client:tablet_1"), ("contact", "2")],
            [("From", "client:tablet_9"), ("contact", "1")],
            [("From", "+33612345678"), ("contact", "1")],
            [("From", "client:tablet_1"), ("contact", "+33899123456")],
        ] {
            let (_, text) = server.twilio_asks(&refused, None).await;
            assert_eq!(text, twilio::REFUSAL);
        }
        let forged = twilio::tests::signature(&dialled[..2]);
        for signature in [forged.as_str(), ""] {
            let (status, text) = server.twilio_asks(&dialled, Some(signature)).await;
            assert_eq!((status, text.as_str()), (StatusCode::FORBIDDEN, ""));
        }
    }

    #[tokio::test]
    async fn each_page_may_use_only_what_its_calls_need() {
        let server = Server::start().await;
        let policy = async |path| {
            let answer = server.send(Method::GET, path, "", OWN_ORIGIN, "").await;
            let headers = ["permissions-policy", "content-security-policy"];
            headers.map(|name| {
                answer
                    .headers()
                    .get(name)
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .to_owned()
            })
        };
        let [permissions, content] = policy(paths::TABLET_PAGE).await;
        assert!(permissions.contains("camera=(self)") && content.contains("twilio.com"));
        let [permissions, content] = policy("/").await;
        assert!(permissions.contains("camera=()") && !content.contains("twilio.com"));
        assert!(permissions.contains("microphone=(self)"));
    }

    #[tokio::test]
    async fn a_tablet_can_have_a_name() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        server.pair(&member).await;
        let path = format!("{}/1", paths::TABLETS);
        for (body, name) in [(r#""Salon""#, Some("Salon")), ("null", None)] {
            let status = server.status(Method::PUT, &path, &member, body).await;
            assert_eq!(status, StatusCode::NO_CONTENT);
            let tablets: Vec<Tablet> = server.json(paths::TABLETS, &member).await;
            let tablet = tablets.first().unwrap();
            assert_eq!(tablet.name.as_ref().map(|name| name.as_str()), name);
        }
    }

    #[tokio::test]
    async fn the_settings_reach_the_tablet() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let (tablet, _) = server.pair(&member).await;
        let state: TabletState = server.json(paths::TABLET_STATE, &tablet).await;
        assert_eq!(state.settings.night_calls, NightCalls::Allowed);

        let status = server
            .status(Method::PUT, paths::SETTINGS, &member, SETTINGS)
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let state: TabletState = server.json(paths::TABLET_STATE, &tablet).await;
        assert_eq!(state.settings.night_calls, NightCalls::Hidden);
        assert_eq!(state.settings.photo_interval.seconds(), 60);

        let invalid = SETTINGS.replace("60", "0");
        let status = server
            .status(Method::PUT, paths::SETTINGS, &member, &invalid)
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn a_removed_tablet_forgets_its_photos() {
        let server = Server::start().await;
        let answer = server
            .send(Method::GET, paths::TABLET_STATE, "", OWN_ORIGIN, "")
            .await;
        assert_eq!(
            answer.headers().get("clear-site-data").unwrap(),
            r#""cache""#
        );
    }

    #[tokio::test]
    async fn the_family_sees_what_a_tablet_reports_until_the_session_ends() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let (tablet, _) = server.pair(&member).await;
        let mut live = server.connect(paths::LIVE_SOCKET, &member).await;
        assert_eq!(next_status(&mut live).await, Some(TabletStatus::NeverSeen));

        let mut screen = server.connect(paths::TABLET_SOCKET, &tablet).await;
        screen.send(Message::text("not a report")).await.unwrap();
        screen.send(Message::text(REPORT)).await.unwrap();
        let report: TabletReport = serde_json::from_str(REPORT).unwrap();
        let mut status = next_status(&mut live).await;
        while status == Some(TabletStatus::NeverSeen) {
            status = next_status(&mut live).await;
        }
        assert_eq!(status, Some(TabletStatus::Online(report)));

        server
            .status(Method::DELETE, paths::SESSION, &member, "")
            .await;
        screen.send(Message::text(REPORT)).await.unwrap();
        assert_eq!(next_status(&mut live).await, None, "the live view closes");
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
