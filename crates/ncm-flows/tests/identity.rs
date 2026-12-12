use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use bytes::Bytes;
use http::{Request, Response};
use ncm_api::Client;
use ncm_core::{
    BoxFuture, Clock, Error, MockTransport, Session, SessionStore, Transport, TransportError,
};
use ncm_crypto::{
    EAPI_KEY, XEAPI_STATIC_KEY, XeapiServerKey, aes128_ecb_decrypt, aes128_ecb_encrypt,
    aes256_ecb_decrypt, xeapi_mid_untransform,
};
use tokio::sync::Notify;

const REQUEST_KEY: [u8; 16] = [8; 16];

struct FixedClock;
impl Clock for FixedClock {
    fn now_ms(&self) -> u64 {
        1_000
    }
}

fn client(transport: impl Transport) -> (Client, Session) {
    let core = ncm_core::Client::builder()
        .base_url("http://127.0.0.1:9")
        .transport(transport)
        .build();
    let client = Client::from_core(core);
    let mut session = client.new_session();
    session.device_id = "DEV".into();
    session.set_xeapi(XeapiServerKey {
        public_key: [7; 32],
        version: "9.5.61".into(),
        sk: "sk".into(),
    });
    session.xeapi.as_mut().unwrap().session_key = Some(REQUEST_KEY);
    (client, session)
}

#[tokio::test]
async fn cold_registration_exchanges_keys_before_storing_the_anonymous_token() {
    use serde_json::json;

    struct ZeroRng;
    impl ncm_core::Rng for ZeroRng {
        fn fill(&self, bytes: &mut [u8]) {
            bytes.fill(0);
        }
    }
    let public_key = [7u8; 32];
    let server_key =
        json!({"publicKey": STANDARD.encode(public_key), "version": "fixture", "sk": "fixture"});
    let encrypted_key = STANDARD.encode(
        ncm_crypto::aes256_ecb_encrypt(
            &XEAPI_STATIC_KEY,
            &serde_json::to_vec(&server_key).unwrap(),
        )
        .unwrap(),
    );
    let timestamp = FixedClock.now_ms().to_string();
    let handshake = Bytes::from(
        json!({"code": 200, "data": {
            "timestamp": timestamp,
            "signature": ncm_crypto::xeapi_sign(&timestamp, "0000000000000000").unwrap(),
            "encryptedData": encrypted_key,
        }})
        .to_string(),
    );
    let registration = Bytes::from(
        aes128_ecb_encrypt(EAPI_KEY, br#"{"code":200,"token":"fresh-token"}"#).unwrap(),
    );
    let calls = Arc::new(AtomicUsize::new(0));
    let step = calls.clone();
    let transport = MockTransport::new(move |request| {
        assert_eq!(request.method(), http::Method::POST);
        match step.fetch_add(1, Ordering::Relaxed) {
            0 | 2 => {
                assert_eq!(request.uri().path(), "/api/bsr/sk/get");
                assert_eq!(request.headers()[http::header::COOKIE], "deviceId=DEV");
                Response::builder()
                    .header("x-encr-ssid", "fixture-session")
                    .body(handshake.clone())
                    .unwrap()
            }
            1 | 3 => {
                assert_eq!(request.uri().path(), "/xeapi/register/anonimous");
                assert_eq!(request.headers()["x-encr-ssid"], "fixture-session");
                Response::new(registration.clone())
            }
            other => panic!("unexpected request at step {other}"),
        }
    });
    let client = Client::from_core(
        ncm_core::Client::builder()
            .clock(FixedClock)
            .rng(ZeroRng)
            .transport(transport)
            .build(),
    );
    let mut session = Session::new("DEV");
    let store = SessionStore::new(session.clone());
    ncm_flows::identity::register_anonymous(&client, &mut session)
        .await
        .unwrap();
    ncm_flows::identity::register_anonymous_store(&client, &store)
        .await
        .unwrap();

    assert_eq!(calls.load(Ordering::Relaxed), 4);
    for state in [session, store.snapshot().state] {
        assert_eq!(state.xeapi.unwrap().server_key.public_key, public_key);
        assert_eq!(state.cookies["MUSIC_A"], "fresh-token");
    }
}

#[tokio::test]
async fn register_anonymous_derives_username_and_stores_music_a() {
    let device_id = "0".repeat(52);
    let expected_username = STANDARD.encode(format!("{device_id} n38B6++x1JyE8DL/mQ+Z3Q=="));
    let encrypted = aes128_ecb_encrypt(
        EAPI_KEY,
        br#"{"code":200,"token":"anon-token","data":{"token":"nested-token"}}"#,
    )
    .unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    let transport = MockTransport::new(move |request| {
        counter.fetch_add(1, Ordering::SeqCst);
        let body = std::str::from_utf8(request.body()).unwrap();
        let c = body.strip_prefix("C=").unwrap().split('&').next().unwrap();
        let ciphertext = URL_SAFE_NO_PAD.decode(c).unwrap();
        let masked = aes128_ecb_decrypt(&REQUEST_KEY, &ciphertext).unwrap();
        let ciphertext = xeapi_mid_untransform(&masked).unwrap();
        let plaintext = aes256_ecb_decrypt(&XEAPI_STATIC_KEY, &ciphertext).unwrap();
        let data: serde_json::Value = serde_json::from_slice(&plaintext).unwrap();
        assert_eq!(
            data["content"],
            format!("username={}", expected_username.replace('=', "%3D"))
        );
        Response::builder()
            .header(http::header::SET_COOKIE, "OTHER=from-header; Path=/")
            .body(Bytes::from(encrypted.clone()))
            .unwrap()
    });
    let (client, session) = client(transport);
    let mut session = session.with_device_id(device_id);
    let store = SessionStore::new(session.clone());

    ncm_flows::identity::register_anonymous(&client, &mut session)
        .await
        .unwrap();
    ncm_flows::identity::register_anonymous_store(&client, &store)
        .await
        .unwrap();

    for state in [session, store.snapshot().state] {
        assert_eq!(state.music_u(), Some("anon-token"));
        assert_eq!(state.cookies["OTHER"], "from-header");
    }
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn register_anonymous_accepts_identity_from_set_cookie() {
    for json in [r#"{"code":200}"#, r#"{"code":200,"token":"cookie-token"}"#] {
        let body = Bytes::from(aes128_ecb_encrypt(EAPI_KEY, json.as_bytes()).unwrap());
        let transport = MockTransport::new(move |_| {
            Response::builder()
                .header(
                    http::header::SET_COOKIE,
                    "MUSIC_A=cookie-token; Max-Age=3600",
                )
                .body(body.clone())
                .unwrap()
        });
        let (client, mut session) = client(transport);
        let store = SessionStore::new(session.clone());

        ncm_flows::identity::register_anonymous(&client, &mut session)
            .await
            .unwrap();
        ncm_flows::identity::register_anonymous_store(&client, &store)
            .await
            .unwrap();

        for state in [session, store.snapshot().state] {
            assert_eq!(state.music_u(), Some("cookie-token"));
            assert_eq!(state.cookie_at("MUSIC_A", u64::MAX), None);
        }
    }
}

#[tokio::test]
async fn explicit_registration_requires_an_identity_from_this_response() {
    for cookie in [
        "MUSIC_U=account; Path=/",
        "MUSIC_A=expired; Max-Age=0",
        "OTHER=unused; MUSIC_A=attribute-only",
    ] {
        let body =
            Bytes::from(aes128_ecb_encrypt(EAPI_KEY, br#"{"code":200,"token":""}"#).unwrap());
        let transport = MockTransport::new(move |_| {
            Response::builder()
                .header(http::header::SET_COOKIE, cookie)
                .body(body.clone())
                .unwrap()
        });
        let (client, mut session) = client(transport);
        session.set_cookie("MUSIC_U", "old-account");
        session.set_cookie("MUSIC_A", "old-anonymous");
        let store = SessionStore::new(session.clone());

        let direct = ncm_flows::identity::register_anonymous(&client, &mut session).await;
        let shared = ncm_flows::identity::register_anonymous_store(&client, &store).await;
        for result in [direct, shared] {
            assert!(matches!(result, Err(Error::Decode(msg)) if msg.contains("no MUSIC_A")));
        }
    }
}

#[tokio::test]
async fn register_anonymous_obeys_the_business_code_before_saving_the_body_token() {
    let body = Bytes::from(
        aes128_ecb_encrypt(
            EAPI_KEY,
            br#"{"code":301,"token":"ignored","msg":"need login"}"#,
        )
        .unwrap(),
    );
    let (client, mut session) = client(MockTransport::new(move |_| Response::new(body.clone())));
    let store = SessionStore::new(session.clone());
    let direct = ncm_flows::identity::register_anonymous(&client, &mut session).await;
    let shared = ncm_flows::identity::register_anonymous_store(&client, &store).await;
    for result in [direct, shared] {
        assert!(matches!(result, Err(Error::AuthRequired { code: 301 })));
    }
    assert!(!session.has_identity());
    assert!(!store.snapshot().state.has_identity());
}

#[tokio::test]
async fn ensure_anonymous_observes_cookie_expiry_on_the_client_clock() {
    let transport = MockTransport::new(|_| panic!("must not call upstream"));
    let client = Client::from_core(
        ncm_core::Client::builder()
            .clock(FixedClock)
            .transport(transport)
            .build(),
    );
    let mut session = Session::from_json(
        r#"{"device_id":"DEV","cookies":{"MUSIC_A":"existing"},"cookie_expires_at":{"MUSIC_A":2000}}"#,
    )
    .unwrap();
    let store = SessionStore::new(session.clone());

    ncm_flows::identity::ensure_anonymous(&client, &mut session)
        .await
        .unwrap();
    ncm_flows::identity::ensure_anonymous_store(&client, &store)
        .await
        .unwrap();
}

#[derive(Clone, Default)]
struct PendingRegistration {
    request_sent: Arc<Notify>,
    response_ready: Arc<Notify>,
}

impl Transport for PendingRegistration {
    fn execute<'a>(
        &'a self,
        request: Request<Bytes>,
    ) -> BoxFuture<'a, Result<Response<Bytes>, TransportError>> {
        Box::pin(async move {
            assert_eq!(request.uri().path(), "/xeapi/register/anonimous");
            assert_eq!(request.headers()["x-deviceid"], "DEV");
            self.request_sent.notify_one();
            self.response_ready.notified().await;
            let body =
                aes128_ecb_encrypt(EAPI_KEY, br#"{"code":200,"token":"old-token"}"#).unwrap();
            Ok(Response::builder()
                .header(http::header::SET_COOKIE, "OLD_COOKIE=stale; Path=/")
                .body(Bytes::from(body))
                .unwrap())
        })
    }
}

#[tokio::test]
async fn replacing_the_session_discards_pending_registration() {
    let transport = PendingRegistration::default();
    let (client, session) = client(transport.clone());
    let store = SessionStore::new(session);
    let registration = ncm_flows::identity::ensure_anonymous_store(&client, &store);
    tokio::pin!(registration);
    tokio::select! {
        result = &mut registration => panic!("registration completed before the response: {result:?}"),
        () = transport.request_sent.notified() => {}
    }
    let mut replacement = Session::new("replacement-device");
    replacement.set_cookie("MUSIC_U", "replacement-account");
    let expected = replacement.to_json().unwrap();
    store.replace(replacement);
    transport.response_ready.notify_one();

    assert!(matches!(registration.await, Err(Error::SessionChanged)));
    assert_eq!(store.snapshot().state.to_json().unwrap(), expected);
}
