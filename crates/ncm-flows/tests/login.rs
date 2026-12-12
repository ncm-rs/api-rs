use std::sync::{Arc, Mutex};

use bytes::Bytes;
use http::{Response, header::SET_COOKIE};

#[tokio::test]
async fn email_login_hashes_the_plaintext_password_and_saves_the_cookie() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let captured = requests.clone();
    let transport = ncm_core::MockTransport::new(move |request| {
        captured
            .lock()
            .unwrap()
            .push((request.uri().path().to_owned(), request.body().to_vec()));
        Response::builder()
            .header(SET_COOKIE, "MUSIC_U=account-token; Max-Age=3600; Path=/")
            .body(Bytes::from_static(br#"{"code":200,"profile":{}}"#))
            .unwrap()
    });
    let client = ncm_api::Client::from_core(
        ncm_core::Client::builder()
            .base_url("http://127.0.0.1:9")
            .transport(transport)
            .build(),
    );
    let mut session = ncm_core::Session::new("device");

    ncm_flows::login::email(&client, &mut session, "user@example.com", "password")
        .await
        .unwrap();

    assert_eq!(session.music_u(), Some("account-token"));
    let requests = requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].0, "/eapi/w/login");
    let body = String::from_utf8_lossy(&requests[0].1);
    let encrypted = body
        .strip_prefix("params=")
        .unwrap()
        .split("&encSecKey=")
        .next()
        .unwrap();
    let plain = String::from_utf8(ncm_crypto::eapi_decrypt(encrypted).unwrap()).unwrap();
    let payload: serde_json::Value =
        serde_json::from_str(plain.split(ncm_crypto::EAPI_SEP).nth(1).unwrap()).unwrap();
    assert_eq!(payload["username"], "user@example.com");
    assert_eq!(payload["password"], "5f4dcc3b5aa765d61d8327deb882cf99");
}

#[tokio::test]
async fn cellphone_captcha_login_saves_the_upstream_cookie() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let captured = requests.clone();
    let transport = ncm_core::MockTransport::new(move |request| {
        captured
            .lock()
            .unwrap()
            .push((request.uri().path().to_owned(), request.body().to_vec()));
        Response::builder()
            .header(SET_COOKIE, "MUSIC_U=account-token; Max-Age=3600; Path=/")
            .body(Bytes::from_static(br#"{"code":200,"data":{}}"#))
            .unwrap()
    });
    let client = ncm_api::Client::from_core(
        ncm_core::Client::builder()
            .base_url("http://127.0.0.1:9")
            .transport(transport)
            .build(),
    );
    let store = ncm_core::SessionStore::new(ncm_core::Session::new("device"));

    ncm_flows::login::cellphone_captcha_store(&client, &store, "13800000000", "123456", None, None)
        .await
        .unwrap();

    let session = store.snapshot();
    assert_eq!(session.state.music_u(), Some("account-token"));
    let requests = requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].0, "/weapi/w/login/cellphone");
    let body = String::from_utf8_lossy(&requests[0].1);
    assert!(body.starts_with("params="));
    assert!(body.contains("&encSecKey="));
}

#[test]
fn qr_login_url_uses_the_upstream_format() {
    assert_eq!(
        ncm_flows::login::qr_url("key value"),
        "https://music.163.com/login?codekey=key value"
    );
}
