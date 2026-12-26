use std::path::Path;

use axum::extract::DefaultBodyLimit;
use axum::http::{HeaderValue, header};
use axum::{Router, middleware, routing};
use family_tablet_model::paths;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::app::App;
use crate::routes::{
    calls, contacts, events, invitations, live, members, pages, phone_app, phones, photos, session,
    settings, tablet, tablets,
};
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
        .route(paths::SIGN_IN_CODE, routing::post(session::create_code))
        .route(
            paths::SIGN_IN_WITH_CODE,
            routing::post(session::sign_in_with_code),
        )
        .route(paths::INVITATION, routing::post(invitations::show))
        .route(
            paths::INVITATION_PASSWORD,
            routing::post(invitations::accept),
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
            routing::get(contacts::face),
        )
        .route(
            &format!("{}/{{id}}/photo", paths::CONTACTS),
            routing::get(contacts::photo)
                .put(contacts::set_photo)
                .layer(DefaultBodyLimit::max(photos::MAX_UPLOAD_BYTES)),
        )
        .route(
            &format!("{}/{{id}}/frame", paths::CONTACTS),
            routing::put(contacts::set_frame),
        )
        .route(paths::CALLS, routing::get(calls::ringing))
        .route(
            &format!("{}/{{id}}", paths::CALLS),
            routing::get(calls::answer).delete(calls::decline),
        )
        .route(paths::PAST_CALLS, routing::get(calls::history))
        .route(
            &format!("{}/{{contact}}", paths::TABLET_CALLS),
            routing::get(calls::place),
        )
        .route(paths::MEMBERS, routing::get(members::list))
        .route(
            paths::PHONES,
            routing::get(phones::options).post(phones::register),
        )
        .route(paths::PHONE_LIST, routing::get(phones::list))
        .route(
            &format!("{}/{{id}}", paths::PHONES),
            routing::delete(phones::remove),
        )
        .route(paths::TEST_RING, routing::post(phones::test_ring))
        .route(paths::PHONE_APP, routing::get(phone_app::show))
        .route(paths::PHONE_APP_FILE, routing::get(phone_app::file))
        .route(
            paths::PHONE_APP_INSTALLER,
            routing::get(phone_app::installer),
        )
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
        .layer(middleware::from_fn(same_origin::check));
    security_headers::add_to(router, transport)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{self, Body};
    use axum::http::{Method, Request, Response, StatusCode};
    use family_tablet_model::{
        AddressKind, AppVersion, CallEnding, CallMessage, CallRoute, CallSignal, CallUpdate,
        Contact, ContactId, Event, FaceFrame, FamilyPhone, FirebaseOptions, IncomingCall,
        Invitation, InvitedContact, Language, LiveTablet, MAX_CONTACTS, Member, NightCalls,
        PairingCode, PastCall, PhoneApp, Photo, RouteReport, RouteTransport, SignInCode, Tablet,
        TabletHangUp, TabletLanguage, TabletReport, TabletState, TabletStatus, Welcome,
    };
    use futures_util::{SinkExt, StreamExt};
    use image::{ImageFormat, RgbImage};
    use jiff::{SignedDuration, Timestamp};
    use serde_json::Value;
    use std::io::Cursor;
    use std::time::Duration;
    use tempfile::TempDir;
    use tokio::net::{TcpListener, TcpStream};
    use tokio::sync::mpsc::UnboundedReceiver;
    use tokio::time;
    use tokio_tungstenite::tungstenite::Message;
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;
    use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};
    use tower::ServiceExt;

    use crate::app::OutsideServices;
    use crate::config::Transport;
    use crate::fake_firebase::{FakeFirebase, REMOVED_PHONE};
    use crate::photo_folder::PhotoFolder;
    use crate::secret::SecretHash;
    use crate::store::{InvitedAs, Store};
    use crate::{apk, password};

    const PASSWORD: &str = "four random words here";
    const SIGN_IN: &str = r#"{"name":"marie","password":"four random words here"}"#;
    const NEW_PASSWORD: &str = "Tambour-Cerise-Nuage-Lilas-Pont-47";
    const CODE: &str = "7K3MQXWP94TDH2RV";
    const TYPED_CODE: &str = r#"{"code":"7k3m-qxwp-94td-h2rv"}"#;
    const EVENT: &str = r#"{"text":"Bonjour","day":"2999-12-22","display":{"appears_at":"2999-12-22T12:00:00","disappears_at":"2999-12-22T17:00:00"}}"#;
    const CONTACT: &str = r#"{"name":"Marie","member":1}"#;
    const FRAME: &str = r#"{"left":0,"top":500,"zoom":200}"#;
    const SETTINGS: &str = r#"{"photo_interval":60,"night_calls":"Hidden"}"#;
    const OWN_ORIGIN: &str = "https://tablet.example";

    const REPORT: &str = r#"{"time":"2026-12-22T10:24:00","message":null,"photo":null,"contacts":[],"night_calls":"Allowed","call":null}"#;

    type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

    struct Server {
        router: Router,
        store: Store,
        folder: TempDir,
    }

    impl Server {
        async fn start() -> Self {
            Self::start_with(OutsideServices::default()).await
        }

        async fn start_with(services: OutsideServices) -> Self {
            Self::start_for_apps_since(None, services).await
        }

        async fn start_for_apps_since(
            oldest: Option<AppVersion>,
            services: OutsideServices,
        ) -> Self {
            let folder = TempDir::new().unwrap();
            let store = Store::open(&folder.path().join("test.db")).await.unwrap();
            store
                .add_member("Marie", &password::hash(PASSWORD).unwrap())
                .await
                .unwrap();
            let photo_folder = PhotoFolder::open(&folder.path().join("photos"))
                .await
                .unwrap();
            let mut app = App::try_new(
                store.clone(),
                photo_folder,
                folder.path().join("app.apk"),
                Transport::HttpsOnly,
                services,
            )
            .unwrap();
            app.oldest_phone_app = oldest;
            Self {
                router: router(app, folder.path()),
                store,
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

        /// What an app in this version gets.
        async fn app_status(
            &self,
            method: Method,
            path: &str,
            cookie: &str,
            version: &str,
        ) -> StatusCode {
            let request = Request::builder()
                .method(method)
                .uri(path)
                .header(header::HOST, "tablet.example")
                .header(header::ORIGIN, OWN_ORIGIN)
                .header(header::COOKIE, cookie)
                .header(header::USER_AGENT, format!("FamilyTablet/{version}"))
                .body(Body::empty())
                .unwrap();
            self.router.clone().oneshot(request).await.unwrap().status()
        }

        /// Makes the calls ring on the phone of this session.
        async fn register(&self, session: &str, installation_id: &str) {
            let body = format!(r#"{{"installation_id":"{installation_id}"}}"#);
            let status = self.status(Method::POST, paths::PHONES, session, &body);
            assert_eq!(status.await, StatusCode::NO_CONTENT);
        }

        async fn json<T: serde::de::DeserializeOwned>(&self, path: &str, cookie: &str) -> T {
            read(self.send(Method::GET, path, cookie, OWN_ORIGIN, "").await).await
        }

        fn files(&self) -> usize {
            std::fs::read_dir(self.folder.path().join("photos"))
                .unwrap()
                .count()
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

        /// Invites someone with this code, until `lifetime` from now.
        async fn invite(
            &self,
            name: &str,
            code: &str,
            invited_as: InvitedAs,
            lifetime: SignedDuration,
        ) {
            let expires_at = Timestamp::now() + lifetime;
            self.store
                .set_invitation(name, &SecretHash::of(code), invited_as, expires_at)
                .await
                .unwrap();
        }

        async fn accept(&self, code: &str) -> Response<Body> {
            let body = format!(r#"{{"code":"{code}","password":"{NEW_PASSWORD}"}}"#);
            self.send(
                Method::POST,
                paths::INVITATION_PASSWORD,
                "",
                OWN_ORIGIN,
                body,
            )
            .await
        }

        async fn installer(&self, member: &str) -> Vec<u8> {
            let path = paths::PHONE_APP_INSTALLER;
            let answer = self.send(Method::GET, path, member, OWN_ORIGIN, "").await;
            assert_eq!(answer.status(), StatusCode::OK);
            let file = body::to_bytes(answer.into_body(), 1 << 20).await.unwrap();
            file.to_vec()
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

    /// The phone and the kind of the next message that Firebase receives.
    async fn next_phone_message(messages: &mut UnboundedReceiver<Value>) -> (String, String) {
        let message = messages.recv().await.unwrap();
        let text = |pointer| {
            message
                .pointer(pointer)
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned()
        };
        (text("/message/fid"), text("/message/data/kind"))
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

    /// Waits until `count` calls are over, and returns them.
    async fn wait_for_history(history: &mut Socket, count: usize) -> Vec<PastCall> {
        loop {
            let Some(Ok(Message::Text(text))) = history.next().await else {
                panic!("the page no longer shows the past calls");
            };
            let calls: Vec<PastCall> = serde_json::from_str(&text).unwrap();
            if calls.len() == count {
                return calls;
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
            (Method::POST, paths::SIGN_IN_CODE.to_owned(), ""),
            (
                Method::POST,
                paths::SIGN_IN_WITH_CODE.to_owned(),
                TYPED_CODE,
            ),
            (Method::POST, paths::INVITATION.to_owned(), TYPED_CODE),
            (Method::POST, paths::TEST_RING.to_owned(), ""),
            (Method::GET, paths::PHONE_LIST.to_owned(), ""),
            (Method::DELETE, format!("{}/1", paths::PHONES), ""),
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
            (Method::GET, format!("{}/1/photo", paths::CONTACTS), ""),
            (
                Method::PUT,
                paths::new_contact_photo(ContactId::new(1), FaceFrame::MIDDLE),
                "photo",
            ),
            (Method::PUT, paths::contact_frame(ContactId::new(1)), FRAME),
            (Method::GET, paths::MEMBERS.to_owned(), ""),
            (Method::GET, paths::PAST_CALLS.to_owned(), ""),
            (Method::GET, paths::PHONE_APP.to_owned(), ""),
            (Method::GET, paths::PHONE_APP_FILE.to_owned(), ""),
            (Method::GET, paths::PHONE_APP_INSTALLER.to_owned(), ""),
            (Method::GET, paths::PHONES.to_owned(), ""),
            (
                Method::POST,
                paths::PHONES.to_owned(),
                r#"{"installation_id":"phone"}"#,
            ),
            (Method::GET, paths::CALLS.to_owned(), ""),
            (Method::GET, format!("{}/1", paths::CALLS), ""),
            (Method::DELETE, format!("{}/1", paths::CALLS), ""),
            (Method::GET, format!("{}/1", paths::TABLET_CALLS), ""),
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
    async fn an_invitation_makes_an_account_once() {
        let server = Server::start().await;
        let hour = SignedDuration::from_hours(1);
        server.invite("Paul", CODE, InvitedAs::Contact, hour).await;
        for _ in 0..2 {
            let answer = server
                .send(Method::POST, paths::INVITATION, "", OWN_ORIGIN, TYPED_CODE)
                .await;
            let invitation: Invitation = read(answer).await;
            assert_eq!(invitation.name, "Paul", "looking does not use it up");
        }
        let weak = r#"{"code":"7K3MQXWP94TDH2RV","password":"four random words here"}"#;
        let status = server
            .status(Method::POST, paths::INVITATION_PASSWORD, "", weak)
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

        let answer = server.accept(CODE).await;
        let paul = cookie(&answer);
        let welcome: Welcome = read(answer).await;
        assert_eq!(welcome.member.name, "Paul");
        assert_eq!(welcome.contact, InvitedContact::OnTablet);
        let contacts: Vec<Contact> = server.json(paths::CONTACTS, &paul).await;
        let contact = contacts.first().unwrap();
        assert_eq!(contact.draft.member, welcome.member.id);
        assert_eq!(contact.draft.name.as_str(), "Paul");

        assert_eq!(server.accept(CODE).await.status(), StatusCode::UNAUTHORIZED);
        let sign_in = format!(r#"{{"name":"paul","password":"{NEW_PASSWORD}"}}"#);
        let status = server
            .status(Method::POST, paths::SESSION, "", &sign_in)
            .await;
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn an_invitation_that_is_old_replaced_or_cancelled_gives_nothing() {
        let server = Server::start().await;
        let hour = SignedDuration::from_hours(1);
        server.invite("Paul", CODE, InvitedAs::Member, -hour).await;
        assert_eq!(server.accept(CODE).await.status(), StatusCode::UNAUTHORIZED);

        server.invite("Paul", CODE, InvitedAs::Member, hour).await;
        server
            .invite("paul", "NEWER", InvitedAs::Member, hour)
            .await;
        assert_eq!(server.accept(CODE).await.status(), StatusCode::UNAUTHORIZED);

        assert!(server.store.remove_member("Paul").await.unwrap().is_some());
        let status = server.accept("NEWER").await.status();
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert!(server.store.remove_member("Paul").await.unwrap().is_none());
    }

    #[tokio::test]
    async fn guessing_an_invitation_is_stopped() {
        let server = Server::start().await;
        let hour = SignedDuration::from_hours(1);
        server.invite("Paul", CODE, InvitedAs::Member, hour).await;
        for _ in 0..10 {
            let status = server.accept("GUESS").await.status();
            assert_eq!(status, StatusCode::UNAUTHORIZED);
        }
        let status = server.accept(CODE).await.status();
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    }

    #[tokio::test]
    async fn an_invitation_changes_the_password_of_a_member() {
        let server = Server::start().await;
        let old_session = server.sign_in().await;
        server
            .status(Method::POST, paths::CONTACTS, &old_session, CONTACT)
            .await;
        let hour = SignedDuration::from_hours(1);
        server.invite("Marie", CODE, InvitedAs::Contact, hour).await;
        let still_open = server.sign_in().await;

        let answer = server.accept(CODE).await;
        let new_session = cookie(&answer);
        let welcome: Welcome = read(answer).await;
        assert_eq!(welcome.contact, InvitedContact::OnTablet);
        let contacts: Vec<Contact> = server.json(paths::CONTACTS, &new_session).await;
        assert_eq!(contacts.len(), 1, "the contact is not there twice");
        for ended in [old_session, still_open] {
            let status = server.status(Method::GET, paths::SESSION, &ended, "").await;
            assert_eq!(status, StatusCode::UNAUTHORIZED);
        }
        let status = server
            .status(Method::POST, paths::SESSION, "", SIGN_IN)
            .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "the old password is gone");
    }

    #[tokio::test]
    async fn an_invitation_works_when_the_last_place_is_taken() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let hour = SignedDuration::from_hours(1);
        server.invite("Paul", CODE, InvitedAs::Contact, hour).await;
        for _ in 0..MAX_CONTACTS {
            server
                .status(Method::POST, paths::CONTACTS, &member, CONTACT)
                .await;
        }
        let welcome: Welcome = read(server.accept(CODE).await).await;
        assert_eq!(welcome.contact, InvitedContact::NoPlaceLeft);
    }

    #[tokio::test]
    async fn a_code_opens_the_app_once_in_a_session_of_its_own() {
        let server = Server::start().await;
        let browser = server.sign_in().await;
        let create = async || {
            let answer = server
                .send(Method::POST, paths::SIGN_IN_CODE, &browser, OWN_ORIGIN, "")
                .await;
            let code: SignInCode = read(answer).await;
            serde_json::to_string(&code).unwrap()
        };
        let give = async |code: String| {
            server
                .send(Method::POST, paths::SIGN_IN_WITH_CODE, "", OWN_ORIGIN, code)
                .await
        };
        let replaced = create().await;
        let code = create().await;
        assert_eq!(give(replaced).await.status(), StatusCode::UNAUTHORIZED);
        let answer = give(code.clone()).await;
        let app = cookie(&answer);
        let member: Member = read(answer).await;
        assert_eq!(member.name, "Marie");
        assert_ne!(app, browser);
        assert_eq!(give(code).await.status(), StatusCode::UNAUTHORIZED);

        let unused = create().await;
        server
            .status(Method::DELETE, paths::SESSION, &browser, "")
            .await;
        assert_eq!(give(unused).await.status(), StatusCode::UNAUTHORIZED);
        let status = server.status(Method::GET, paths::SESSION, &app, "").await;
        assert_eq!(status, StatusCode::OK, "the app stays signed in");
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
    async fn a_contact_reaches_the_tablet_with_their_face() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let (tablet, _) = server.pair(&member).await;
        let status = server
            .status(Method::POST, paths::CONTACTS, &member, CONTACT)
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let contacts: Vec<Contact> = server.json(paths::CONTACTS, &member).await;
        let contact = contacts.first().unwrap();

        let path = format!("{}/{}", paths::CONTACTS, contact.id.get());
        let face = format!("{path}/face");
        let new_photo = paths::new_contact_photo(contact.id, FaceFrame::MIDDLE);
        let status = server.status(Method::GET, &face, &tablet, "").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        for version in 1..=2 {
            let answer = server
                .send(Method::PUT, &new_photo, &member, OWN_ORIGIN, photo_file())
                .await;
            assert_eq!(answer.status(), StatusCode::NO_CONTENT);
            let state: TabletState = server.json(paths::TABLET_STATE, &tablet).await;
            let card = state.contacts.first().unwrap();
            assert_eq!(card.face.unwrap().get(), version);
            let address = paths::contact_face(card.id, card.face.unwrap());
            assert_eq!(
                server.status(Method::GET, &address, &tablet, "").await,
                StatusCode::OK
            );
            assert_eq!(server.files(), 2, "a new photo replaces the old one");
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
    async fn the_face_shows_another_part_of_the_photo_that_the_server_has() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let (tablet, _) = server.pair(&member).await;
        server
            .status(Method::POST, paths::CONTACTS, &member, CONTACT)
            .await;
        let id = ContactId::new(1);
        let frame = paths::contact_frame(id);
        let status = server.status(Method::PUT, &frame, &member, FRAME).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "there is no photo yet");
        let new_photo = paths::new_contact_photo(id, FaceFrame::MIDDLE);
        server
            .send(Method::PUT, &new_photo, &member, OWN_ORIGIN, photo_file())
            .await;

        let contact = || async {
            let contacts: Vec<Contact> = server.json(paths::CONTACTS, &member).await;
            contacts.into_iter().next().unwrap()
        };
        let before = contact().await;
        assert_eq!(before.frame, Some(FaceFrame::MIDDLE));
        let status = server.status(Method::PUT, &frame, &member, FRAME).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let after = contact().await;
        assert_eq!(after.frame, FaceFrame::try_new(0, 500, 200).ok());
        assert_ne!(after.face, before.face, "the face has a new address");
        assert_eq!(server.files(), 2, "the photo and its face");

        let whole = paths::contact_photo(id, after.face.unwrap());
        let status = server.status(Method::GET, &whole, &member, "").await;
        assert_eq!(status, StatusCode::OK);
        let status = server.status(Method::GET, &whole, &tablet, "").await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "a tablet needs the face");
        let outside = FRAME.replace("500", "1001");
        let status = server.status(Method::PUT, &frame, &member, &outside).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn a_contacts_photo_that_cannot_be_used_leaves_no_file() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let new_photo = paths::new_contact_photo(ContactId::new(1), FaceFrame::MIDDLE);
        for (file, refusal) in [
            (photo_file(), StatusCode::NOT_FOUND),
            (b"photo".to_vec(), StatusCode::UNPROCESSABLE_ENTITY),
        ] {
            let answer = server
                .send(Method::PUT, &new_photo, &member, OWN_ORIGIN, file)
                .await;
            assert_eq!(answer.status(), refusal);
            assert_eq!(server.files(), 0);
        }
    }

    #[tokio::test]
    async fn more_contacts_than_the_screen_shows_are_refused() {
        let server = Server::start().await;
        let member = server.sign_in().await;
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
        assert_eq!(members.first().unwrap().name, "Marie");
        server
            .status(Method::POST, paths::CONTACTS, &member, CONTACT)
            .await;
        let to_marie = paths::tablet_call(ContactId::new(1));

        let mut ringing = server.connect(paths::CALLS, &member).await;
        let mut caller = server.connect(&to_marie, &tablet).await;
        let call = wait_for_calls(&mut ringing, 1).await.unwrap();
        let mut answerer = server.connect(&paths::call(call.id), &member).await;
        wait_for_calls(&mut ringing, 0).await;
        for side in [&mut caller, &mut answerer] {
            let update = next_update(side).await;
            assert_eq!(update, Some(CallUpdate::Answered(Vec::new())));
        }
        let offer = CallSignal::Offer("offer".to_owned());
        let route = CallRoute {
            own: AddressKind::Local,
            other: AddressKind::Local,
            transport: RouteTransport::Udp,
        };
        let report = RouteReport {
            is_connected: true,
            route: Some(route),
            offered: vec![AddressKind::Local],
        };
        // The server has read the report once the other side has the offer.
        for message in [
            CallMessage::Route(report),
            CallMessage::Signal(offer.clone()),
        ] {
            let text = serde_json::to_string(&message).unwrap();
            caller.send(Message::text(text)).await.unwrap();
        }
        let update = next_update(&mut answerer).await;
        assert_eq!(update, Some(CallUpdate::Signal(offer)));
        answerer.close(None).await.unwrap();
        assert_eq!(next_update(&mut caller).await, None, "it is hung up");
        let mut history = server.connect(paths::PAST_CALLS, &member).await;
        let calls = wait_for_history(&mut history, 1).await;
        let call = calls.first().unwrap();
        assert_eq!(call.contact.as_str(), "Marie");
        assert_eq!(call.talk_seconds, Some(0));
        assert_eq!(call.ending, CallEnding::FamilyHungUp);

        let mut caller = server.connect(&to_marie, &tablet).await;
        let call = wait_for_calls(&mut ringing, 1).await.unwrap();
        let path = paths::call(call.id);
        let status = server.status(Method::DELETE, &path, &member, "").await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        assert_eq!(next_update(&mut caller).await, Some(CallUpdate::Unanswered));
        let mut late = server.connect(&path, &member).await;
        assert_eq!(next_update(&mut late).await, Some(CallUpdate::Unanswered));
        wait_for_history(&mut history, 2).await;

        let mut caller = server.connect(&to_marie, &tablet).await;
        let call = wait_for_calls(&mut ringing, 1).await.unwrap();
        let mut answerer = server.connect(&paths::call(call.id), &member).await;
        assert!(next_update(&mut answerer).await.is_some());
        caller.close(None).await.unwrap();
        assert_eq!(next_update(&mut answerer).await, None, "it is hung up");
        wait_for_history(&mut history, 3).await;

        let caller = server.connect(&to_marie, &tablet).await;
        wait_for_calls(&mut ringing, 1).await;
        drop(caller);
        wait_for_calls(&mut ringing, 0).await;
        let calls = wait_for_history(&mut history, 4).await;
        let endings: Vec<CallEnding> = calls.iter().map(|call| call.ending).collect();
        let expected = [
            CallEnding::Abandoned,
            CallEnding::Unconnected,
            CallEnding::Declined,
            CallEnding::FamilyHungUp,
        ];
        assert_eq!(endings, expected, "the last call comes first");

        let to_nobody = paths::tablet_call(ContactId::new(2));
        let mut caller = server.connect(&to_nobody, &tablet).await;
        assert_eq!(next_update(&mut caller).await, Some(CallUpdate::NoContact));
    }

    #[tokio::test]
    async fn a_call_rings_on_the_phones_until_it_is_declined() {
        let mut fake = FakeFirebase::start().await;
        let server = Server::start_with(OutsideServices {
            relay: None,
            firebase: Some(fake.firebase),
        })
        .await;
        let (phone, removed) = (server.sign_in().await, server.sign_in().await);
        let options: FirebaseOptions = server.json(paths::PHONES, &phone).await;
        assert_eq!(options.project_id, "family");
        for (session, installation_id) in [(&phone, "phone"), (&removed, REMOVED_PHONE)] {
            let body = format!(r#"{{"installation_id":"{installation_id}"}}"#);
            let answer = server
                .send(Method::POST, paths::PHONES, session, OWN_ORIGIN, body)
                .await;
            assert_eq!(answer.status(), StatusCode::NO_CONTENT);
            assert_eq!(cookie(&answer), *session, "the session goes on");
        }
        let (tablet, _) = server.pair(&phone).await;
        server
            .status(Method::POST, paths::CONTACTS, &phone, CONTACT)
            .await;
        let to_marie = paths::tablet_call(ContactId::new(1));

        let mut ringing = server.connect(paths::CALLS, &phone).await;
        let _caller = server.connect(&to_marie, &tablet).await;
        let call = wait_for_calls(&mut ringing, 1).await.unwrap();
        let path = paths::call(call.id);
        let mut told = Vec::new();
        for _ in 0..2 {
            told.push(next_phone_message(&mut fake.messages).await);
        }
        told.sort();
        let ring = |installation_id: &str| (installation_id.to_owned(), "ring".to_owned());
        assert_eq!(told, [ring("phone"), ring(REMOVED_PHONE)]);
        server.status(Method::DELETE, &path, &phone, "").await;
        let stop = ("phone".to_owned(), "stop".to_owned());
        assert_eq!(next_phone_message(&mut fake.messages).await, stop);

        server
            .status(Method::DELETE, paths::SESSION, &phone, "")
            .await;
        let member = server.sign_in().await;
        let mut ringing = server.connect(paths::CALLS, &member).await;
        let _caller = server.connect(&to_marie, &tablet).await;
        wait_for_calls(&mut ringing, 1).await;
        time::sleep(Duration::from_millis(200)).await;
        assert!(fake.messages.try_recv().is_err(), "no phone is signed in");
    }

    #[tokio::test]
    async fn only_a_session_with_a_phone_asks_for_a_test_ring() {
        let server = Server::start_with(OutsideServices {
            relay: None,
            firebase: Some(FakeFirebase::start().await.firebase),
        })
        .await;
        let member = server.sign_in().await;
        let ask = async || {
            server
                .status(Method::POST, paths::TEST_RING, &member, "")
                .await
        };
        assert_eq!(ask().await, StatusCode::NOT_FOUND);
        let phone = r#"{"installation_id":"phone"}"#;
        server
            .status(Method::POST, paths::PHONES, &member, phone)
            .await;
        assert_eq!(ask().await, StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn a_phone_needs_a_firebase_project_and_an_id() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let status = async |method, body| server.status(method, paths::PHONES, &member, body).await;
        assert_eq!(status(Method::GET, "").await, StatusCode::NOT_FOUND);
        let test = server.status(Method::POST, paths::TEST_RING, &member, "");
        assert_eq!(test.await, StatusCode::NOT_FOUND);
        let empty = status(Method::POST, r#"{"installation_id":""}"#).await;
        assert_eq!(empty, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn the_family_sees_the_version_of_each_phone() {
        let server = Server::start().await;
        let browser = server.sign_in().await;
        let phones =
            async || -> Vec<FamilyPhone> { server.json(paths::PHONE_LIST, &browser).await };
        let session = async |phone: &str, version| {
            server
                .app_status(Method::GET, paths::SESSION, phone, version)
                .await
        };
        let phone = server.sign_in().await;
        // The app speaks to the server before the phone can ring.
        session(&phone, "0.2.2").await;
        assert_eq!(phones().await, []);
        server.register(&phone, "phone").await;
        let listed = phones().await;
        let [listed] = listed.as_slice() else {
            panic!("one phone rings: {listed:?}");
        };
        assert_eq!(listed.owner, "Marie");
        assert_eq!(listed.app_version, Some(AppVersion::new(0, 2, 2)));
        let last_contact = listed.last_contact.unwrap();
        assert!(Timestamp::now() - last_contact < SignedDuration::from_secs(10));

        server.status(Method::GET, paths::SESSION, &phone, "").await;
        let version = phones().await.first().unwrap().app_version;
        assert_eq!(version, Some(AppVersion::new(0, 2, 2)), "it stays known");
        session(&phone, "0.3.0").await;
        let version = phones().await.first().unwrap().app_version;
        assert_eq!(version, Some(AppVersion::new(0, 3, 0)));

        let old_phone = server.sign_in().await;
        server.register(&old_phone, "old phone").await;
        let contact = async || {
            let phones = phones().await;
            let phone = phones.iter().find(|phone| phone.app_version.is_none());
            phone.unwrap().last_contact
        };
        assert_eq!(contact().await, None);
        server
            .status(Method::GET, paths::PHONE_APP, &old_phone, "")
            .await;
        assert!(contact().await.is_some(), "the daily check is a contact");
    }

    #[tokio::test]
    async fn the_family_removes_only_a_phone_that_is_gone() {
        let server = Server::start().await;
        let browser = server.sign_in().await;
        let phone = server.sign_in().await;
        server.register(&phone, "phone").await;
        let listed: Vec<FamilyPhone> = server.json(paths::PHONE_LIST, &browser).await;
        let [listed] = listed.as_slice() else {
            panic!("one phone rings: {listed:?}");
        };
        let path = format!("{}/{}", paths::PHONES, listed.id.0);
        let remove = async || server.status(Method::DELETE, &path, &browser, "").await;
        let session = async || server.status(Method::GET, paths::SESSION, &phone, "").await;

        server
            .app_status(Method::GET, paths::SESSION, &phone, "0.3.0")
            .await;
        assert_eq!(remove().await, StatusCode::NOT_FOUND, "it is in use");
        assert_eq!(session().await, StatusCode::OK);

        let token = phone.split_once('=').unwrap().1;
        let long_ago = Timestamp::now() - SignedDuration::from_hours(49);
        let session_hash = SecretHash::of(token);
        let contact = server
            .store
            .set_phone_contact(&session_hash, None, long_ago);
        contact.await.unwrap();
        assert_eq!(remove().await, StatusCode::NO_CONTENT);
        assert_eq!(remove().await, StatusCode::NOT_FOUND);
        assert_eq!(session().await, StatusCode::UNAUTHORIZED);
        let listed: Vec<FamilyPhone> = server.json(paths::PHONE_LIST, &browser).await;
        assert_eq!(listed, []);
    }

    #[tokio::test]
    async fn an_app_that_is_too_old_can_only_update_and_sign_out() {
        let oldest = Some(AppVersion::new(0, 3, 0));
        let server = Server::start_for_apps_since(oldest, OutsideServices::default()).await;
        std::fs::write(server.folder.path().join("app.apk"), "abc").unwrap();
        let phone = server.sign_in().await;
        let status =
            async |method, path, version| server.app_status(method, path, &phone, version).await;
        let refused = StatusCode::UPGRADE_REQUIRED;
        for path in [paths::SESSION, paths::EVENTS, paths::PHOTOS, paths::TABLETS] {
            assert_eq!(status(Method::GET, path, "0.2.9").await, refused, "{path}");
        }
        for path in [paths::PHONE_APP, paths::PHONE_APP_FILE] {
            assert_eq!(status(Method::GET, path, "0.2.9").await, StatusCode::OK);
        }
        for version in ["0.3.0", "0.3.1", "1.0.0"] {
            let answer = status(Method::GET, paths::SESSION, version).await;
            assert_eq!(answer, StatusCode::OK, "{version}");
        }
        let sign_out = status(Method::DELETE, paths::SESSION, "0.2.9").await;
        assert_eq!(sign_out, StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn only_a_phone_app_can_be_too_old() {
        let oldest = Some(AppVersion::new(0, 3, 0));
        let server = Server::start_for_apps_since(oldest, OutsideServices::default()).await;
        let browser = server.sign_in().await;
        let session = async |cookie| server.status(Method::GET, paths::SESSION, cookie, "").await;
        assert_eq!(session(&browser).await, StatusCode::OK);

        let (tablet, _) = server.pair(&browser).await;
        let status = server.app_status(Method::GET, paths::TABLET_STATE, &tablet, "0.2.2");
        assert_eq!(status.await, StatusCode::OK);

        let old_phone = server.sign_in().await;
        server.register(&old_phone, "old phone").await;
        let status = session(&old_phone).await;
        assert_eq!(status, StatusCode::UPGRADE_REQUIRED, "it gives no version");
    }

    #[tokio::test]
    async fn the_phones_get_the_app_once_it_is_built() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let status = async |path| server.status(Method::GET, path, &member, "").await;
        assert_eq!(status(paths::PHONE_APP).await, StatusCode::NOT_FOUND);
        assert_eq!(status(paths::PHONE_APP_FILE).await, StatusCode::NOT_FOUND);
        let installer = status(paths::PHONE_APP_INSTALLER).await;
        assert_eq!(installer, StatusCode::NOT_FOUND);

        std::fs::write(server.folder.path().join("app.apk"), "abc").unwrap();
        let app: PhoneApp = server.json(paths::PHONE_APP, &member).await;
        let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(app.sha256, hash);
        let age = Timestamp::now() - app.installed_at.unwrap();
        assert!(age < SignedDuration::from_mins(1), "{age}");
        let answer = server
            .send(Method::GET, paths::PHONE_APP_FILE, &member, OWN_ORIGIN, "")
            .await;
        let file = body::to_bytes(answer.into_body(), 10).await.unwrap();
        assert_eq!(file, "abc");
        let file = server.installer(&member).await;
        assert_eq!(file, b"abc", "a file without a signature stays as it is");
    }

    #[tokio::test]
    async fn an_installer_signs_in_whoever_downloaded_it() {
        let server = Server::start().await;
        let browser = server.sign_in().await;
        let plain = apk::sample(b"signature");
        std::fs::write(server.folder.path().join("app.apk"), &plain).unwrap();
        let app: PhoneApp = server.json(paths::PHONE_APP, &browser).await;
        let download = async || {
            let file = server.installer(&browser).await;
            let text = String::from_utf8_lossy(&file).into_owned();
            let (_, note) = text
                .split_once("familytablet:https://tablet.example#")
                .unwrap();
            let (code, hash) = note.split_once('\n').unwrap();
            assert!(
                hash.starts_with(&app.sha256),
                "an update compares this hash"
            );
            code.to_owned()
        };
        let give = async |code: &str| {
            let body = format!(r#"{{"code":"{code}"}}"#);
            server
                .status(Method::POST, paths::SIGN_IN_WITH_CODE, "", &body)
                .await
        };
        let replaced = download().await;
        let code = download().await;
        server
            .status(Method::POST, paths::SIGN_IN_CODE, &browser, "")
            .await;
        assert_eq!(give(&replaced).await, StatusCode::UNAUTHORIZED);
        assert_eq!(
            give(&code).await,
            StatusCode::OK,
            "the button leaves it alone"
        );
        assert_eq!(give(&code).await, StatusCode::UNAUTHORIZED);

        let code = SecretHash::of(&download().await);
        let session = SecretHash::of("session");
        for (minutes, works) in [(31, false), (29, true)] {
            let now = Timestamp::now() + SignedDuration::from_mins(minutes);
            let expires_at = now + SignedDuration::from_hours(1);
            let used = server
                .store
                .use_sign_in_code(&code, &session, now, expires_at);
            assert_eq!(
                used.await.unwrap().is_some(),
                works,
                "after {minutes} minutes"
            );
        }
    }

    #[tokio::test]
    async fn each_page_may_use_only_what_its_calls_need() {
        let server = Server::start().await;
        for (path, camera) in [(paths::TABLET_PAGE, "camera=(self)"), ("/", "camera=()")] {
            let answer = server.send(Method::GET, path, "", OWN_ORIGIN, "").await;
            let policy = answer.headers().get("permissions-policy").unwrap();
            let policy = policy.to_str().unwrap();
            assert!(policy.contains(camera), "{path}: {policy}");
            assert!(policy.contains("microphone=(self)"), "{path}: {policy}");
        }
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
    async fn the_family_sees_the_version_of_a_tablets_app() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let (tablet, _) = server.pair(&member).await;
        let version = async || {
            let tablets: Vec<Tablet> = server.json(paths::TABLETS, &member).await;
            tablets.first().unwrap().app_version
        };
        server
            .status(Method::GET, paths::TABLET_STATE, &tablet, "")
            .await;
        assert_eq!(version().await, None, "a browser has none");
        for patch in [2, 3] {
            let sent = format!("0.2.{patch}");
            server
                .app_status(Method::GET, paths::TABLET_STATE, &tablet, &sent)
                .await;
            assert_eq!(version().await, Some(AppVersion::new(0, 2, patch)));
        }
    }

    #[tokio::test]
    async fn the_settings_reach_the_tablet() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let (tablet, _) = server.pair(&member).await;
        let state: TabletState = server.json(paths::TABLET_STATE, &tablet).await;
        assert_eq!(state.settings.night_calls, NightCalls::Allowed);
        assert_eq!(state.settings.tablet_hang_up, TabletHangUp::Hidden);

        let status = server
            .status(Method::PUT, paths::SETTINGS, &member, SETTINGS)
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let state: TabletState = server.json(paths::TABLET_STATE, &tablet).await;
        assert_eq!(state.settings.night_calls, NightCalls::Hidden);
        assert_eq!(state.settings.photo_interval.seconds(), 60);

        assert_eq!(state.settings.tablet_hang_up, TabletHangUp::Hidden);

        let allowed = SETTINGS.replace('}', r#","tablet_hang_up":"Allowed"}"#);
        server
            .status(Method::PUT, paths::SETTINGS, &member, &allowed)
            .await;
        let state: TabletState = server.json(paths::TABLET_STATE, &tablet).await;
        assert_eq!(state.settings.tablet_hang_up, TabletHangUp::Allowed);

        // A page opened before the languages does not give one.
        let german = SETTINGS.replace('}', r#","language":{"Fixed":"German"}}"#);
        for sent in [german.as_str(), SETTINGS] {
            server
                .status(Method::PUT, paths::SETTINGS, &member, sent)
                .await;
            let state: TabletState = server.json(paths::TABLET_STATE, &tablet).await;
            let language = TabletLanguage::Fixed(Language::German);
            assert_eq!(state.settings.language, language);
        }

        let invalid = SETTINGS.replace("60", "0");
        let status = server
            .status(Method::PUT, paths::SETTINGS, &member, &invalid)
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn a_removed_tablet_forgets_its_photos_and_a_new_one_keeps_the_page() {
        let server = Server::start().await;
        let member = server.sign_in().await;
        let (tablet, _) = server.pair(&member).await;
        let tablets: Vec<Tablet> = server.json(paths::TABLETS, &member).await;
        let path = format!("{}/{}", paths::TABLETS, tablets.first().unwrap().id.get());
        server.status(Method::DELETE, &path, &member, "").await;

        let answer = server
            .send(Method::GET, paths::TABLET_STATE, &tablet, OWN_ORIGIN, "")
            .await;
        assert_eq!(answer.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(answer.headers()["clear-site-data"], r#""cache""#);
        let expired = answer.headers()[header::SET_COOKIE].to_str().unwrap();
        assert!(expired.contains("Max-Age=0"), "{expired}");

        let answer = server
            .send(Method::GET, paths::TABLET_STATE, "", OWN_ORIGIN, "")
            .await;
        assert_eq!(answer.status(), StatusCode::UNAUTHORIZED);
        assert!(!answer.headers().contains_key("clear-site-data"));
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
