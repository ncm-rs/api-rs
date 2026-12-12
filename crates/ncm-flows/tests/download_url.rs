use std::sync::{Arc, Mutex};

use bytes::Bytes;
use http::Response;
use ncm_api::{Client, Level};
use ncm_core::{Error, MockTransport, Platform, Session, SessionStore};
use serde_json::Value;

#[derive(Clone, Debug)]
struct Captured {
    uri: String,
    body: String,
    cookie: String,
    user_agent: String,
}

fn eapi_payload(body: &str) -> Value {
    let params = body.strip_prefix("params=").expect("eapi params body");
    let plain = ncm_crypto::eapi_decrypt(params).unwrap();
    let plain = String::from_utf8(plain).unwrap();
    serde_json::from_str(plain.split(ncm_crypto::EAPI_SEP).nth(1).unwrap()).unwrap()
}

fn client(transport: MockTransport) -> Client {
    let core = ncm_core::Client::builder()
        .base_url("http://127.0.0.1:9")
        .transport(transport)
        .build();
    Client::from_core(core)
}

fn session() -> Session {
    Session::new("DEV")
}

fn capture(body: &'static str) -> (Arc<Mutex<Vec<Captured>>>, MockTransport) {
    let log = Arc::new(Mutex::new(Vec::new()));
    let sink = log.clone();
    let transport = MockTransport::new(move |request| {
        sink.lock().unwrap().push(Captured {
            uri: request.uri().to_string(),
            body: String::from_utf8_lossy(request.body()).to_string(),
            cookie: request
                .headers()
                .get(http::header::COOKIE)
                .and_then(|value| value.to_str().ok())
                .unwrap_or_default()
                .to_owned(),
            user_agent: request
                .headers()
                .get(http::header::USER_AGENT)
                .and_then(|value| value.to_str().ok())
                .unwrap_or_default()
                .to_owned(),
        });
        Response::new(Bytes::from(body))
    });
    (log, transport)
}

#[tokio::test]
async fn download_url_is_one_eapi_call() {
    let (log, transport) =
        capture(r#"{"code":200,"data":{"id":33894312,"url":"http://cdn.example/a.mp3","fee":0}}"#);
    let client = client(transport);
    let mut session = session();

    let url =
        ncm_flows::song::download_url(&client, &mut session, 33894312, Level::Exhigh, Some(true))
            .await
            .unwrap();
    assert_eq!(url, "http://cdn.example/a.mp3");

    let captured = log.lock().unwrap();
    assert_eq!(captured.len(), 1);
    assert_eq!(
        captured[0].uri,
        "http://127.0.0.1:9/eapi/song/enhance/download/url/v1"
    );

    let payload = eapi_payload(&captured[0].body);
    assert_eq!(payload["id"], "33894312");
    assert_eq!(payload["level"], "exhigh");
    assert_eq!(payload["immerseType"], "c51");
    assert!(payload.get("unblock").is_none());
}

#[tokio::test]
async fn null_url_is_reported_as_a_restriction() {
    let (_log, transport) =
        capture(r#"{"code":200,"data":{"id":1,"url":null,"fee":1,"freeTrialInfo":{}}}"#);
    let client = client(transport);
    let mut session = session();

    let error = ncm_flows::song::download_url(&client, &mut session, 1, Level::Exhigh, None)
        .await
        .unwrap_err();
    assert!(
        matches!(error, Error::Decode(message) if message == "song/download/url: upstream returned no url (trial/region/fee restriction)")
    );
}

#[tokio::test]
async fn upstream_code_is_propagated() {
    let (_log, transport) = capture(r#"{"code":400,"msg":"参数错误"}"#);
    let client = client(transport);
    let mut session = session();

    let error = ncm_flows::song::download_url(&client, &mut session, 1, Level::Exhigh, None)
        .await
        .unwrap_err();
    assert!(matches!(error, Error::Api { code: 400, .. }));
}

#[tokio::test]
async fn download_url_store_discards_the_response_after_session_replacement() {
    let store = SessionStore::new(session());
    let in_flight = store.clone();
    let client = client(MockTransport::new(move |request| {
        let payload = eapi_payload(std::str::from_utf8(request.body()).unwrap());
        assert_eq!(payload["header"]["deviceId"], "DEV");
        in_flight.replace(Session::new("NEXT"));
        Response::builder()
            .header(http::header::SET_COOKIE, "MUSIC_U=old")
            .body(Bytes::from_static(
                br#"{"code":200,"data":{"id":1,"url":"https://media.invalid/old"}}"#,
            ))
            .unwrap()
    }));

    let result =
        ncm_flows::song::download_url_store(&client, &store, 1, Level::Standard, None).await;
    assert!(matches!(result, Err(Error::SessionChanged)));
    let current = store.snapshot().state;
    assert_eq!(current.device_id, "NEXT");
    assert!(!current.cookies.contains_key("MUSIC_U"));
}

#[tokio::test]
async fn works_when_client_defaults_to_android() {
    // The API metadata says `platforms = ["pc"]`; a client whose default is
    // Android must still pick the PC fingerprint for this call.
    let transport =
        MockTransport::json(r#"{"code":200,"data":{"id":1,"url":"http://cdn.example/x.mp3"}}"#);
    let core = ncm_core::Client::builder()
        .default_platform(Platform::Android)
        .base_url("http://127.0.0.1:9")
        .transport(transport)
        .build();
    let client = Client::from_core(core);
    let mut session = session();

    let url = ncm_flows::song::download_url(&client, &mut session, 1, Level::Standard, None)
        .await
        .unwrap();
    assert_eq!(url, "http://cdn.example/x.mp3");
}

#[tokio::test]
async fn vivid_download_uses_android_cookie_overrides() {
    let (log, transport) =
        capture(r#"{"code":200,"data":{"id":1,"url":"http://cdn.example/x.mp3"}}"#);
    let client = client(transport);
    let mut session = session();
    session.set_cookie("os", "pc");
    session.set_cookie("appver", "old-version");

    ncm_flows::song::download_url(&client, &mut session, 1, Level::Vivid, None)
        .await
        .unwrap();

    let captured = log.lock().unwrap();
    assert_eq!(captured.len(), 1);
    let payload = eapi_payload(&captured[0].body);
    assert_eq!(payload["header"]["os"], "android");
    assert_eq!(payload["header"]["appver"], "9.5.61");
    assert_eq!(
        captured[0].user_agent,
        "NeteaseMusic 9.0.90/5038 (iPhone; iOS 16.2; zh_CN)"
    );
    assert!(
        captured[0]
            .cookie
            .split("; ")
            .any(|value| value == "os=android")
    );
    assert!(
        captured[0]
            .cookie
            .split("; ")
            .any(|value| value == "appver=9.5.61")
    );
    assert!(session.cookies["os"] == "pc");
    assert!(session.cookies["appver"] == "old-version");
}
