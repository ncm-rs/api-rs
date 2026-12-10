use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use bytes::Bytes;
use http::Response;
use ncm_api::Client;
use ncm_core::MockTransport;
use ncm_crypto::{EAPI_KEY, XeapiServerKey, aes128_ecb_encrypt};

fn with_server_key(client: Client) -> Client {
    client.session().write().unwrap().set_xeapi(XeapiServerKey {
        public_key: [7u8; 32],
        version: "9.5.61".into(),
        sk: "sk".into(),
    });
    client
}

fn client(transport: MockTransport) -> Client {
    let core = ncm_core::Client::builder()
        .base_url("http://127.0.0.1:9")
        .transport(transport)
        .device_id("DEV")
        .build();
    with_server_key(Client::from_core(core))
}

#[tokio::test]
async fn register_anonymous_stores_music_a() {
    let encrypted = aes128_ecb_encrypt(EAPI_KEY, br#"{"code":200,"token":"anon-token"}"#).unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    let transport = MockTransport::new(move |request| {
        counter.fetch_add(1, Ordering::SeqCst);
        let body = String::from_utf8_lossy(request.body());
        assert!(body.contains("C="), "{body}");
        Response::new(Bytes::from(encrypted.clone()))
    });
    let client = client(transport);

    ncm_flows::identity::register_anonymous(&client)
        .await
        .unwrap();

    let session = client.session().read().unwrap();
    assert_eq!(
        session.cookies.get("MUSIC_A").map(String::as_str),
        Some("anon-token")
    );
    assert!(session.has_identity());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn ensure_anonymous_skips_when_identity_exists() {
    let transport = MockTransport::new(|_| panic!("must not call upstream"));
    let client = client(transport);
    client
        .session()
        .write()
        .unwrap()
        .set_cookie("MUSIC_A", "existing");

    ncm_flows::identity::ensure_anonymous(&client)
        .await
        .unwrap();
}
