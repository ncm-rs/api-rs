use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use bytes::Bytes;
use http::Response;
use ncm_api::Client;
use ncm_core::{MockTransport, Session};
use ncm_crypto::{
    EAPI_KEY, XEAPI_STATIC_KEY, XeapiServerKey, aes128_ecb_decrypt, aes128_ecb_encrypt,
    aes256_ecb_decrypt, anonymous_username, xeapi_mid_untransform,
};

const REQUEST_KEY: [u8; 16] = [8; 16];

fn client(transport: MockTransport) -> (Client, Session) {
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
async fn register_anonymous_derives_username_and_stores_music_a() {
    let encrypted = aes128_ecb_encrypt(EAPI_KEY, br#"{"code":200,"token":"anon-token"}"#).unwrap();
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
        let username = anonymous_username("DEV")
            .replace('+', "%2B")
            .replace('/', "%2F")
            .replace('=', "%3D");
        assert_eq!(data["content"], format!("username={username}"));
        Response::new(Bytes::from(encrypted.clone()))
    });
    let (client, mut session) = client(transport);

    ncm_flows::identity::register_anonymous(&client, &mut session)
        .await
        .unwrap();

    assert_eq!(
        session.cookies.get("MUSIC_A").map(String::as_str),
        Some("anon-token")
    );
    assert!(session.has_identity());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn register_anonymous_accepts_identity_from_set_cookie() {
    let body = Bytes::from(aes128_ecb_encrypt(EAPI_KEY, br#"{"code":200}"#).unwrap());
    let transport = MockTransport::new(move |_| {
        Response::builder()
            .header(http::header::SET_COOKIE, "MUSIC_A=cookie-token; Path=/")
            .body(body.clone())
            .unwrap()
    });
    let (client, mut session) = client(transport);

    ncm_flows::identity::register_anonymous(&client, &mut session)
        .await
        .unwrap();

    assert_eq!(session.music_u(), Some("cookie-token"));
}

#[tokio::test]
async fn ensure_anonymous_skips_when_identity_exists() {
    let transport = MockTransport::new(|_| panic!("must not call upstream"));
    let (client, mut session) = client(transport);
    session.set_cookie("MUSIC_A", "existing");

    ncm_flows::identity::ensure_anonymous(&client, &mut session)
        .await
        .unwrap();
}
