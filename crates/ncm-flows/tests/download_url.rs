use std::sync::{Arc, Mutex};

use bytes::Bytes;
use http::Response;
use ncm_api::{Client, Level};
use ncm_core::{MockTransport, Platform, Session};
use serde_json::Value;

#[derive(Clone, Debug)]
struct Captured {
    uri: String,
    body: String,
}

fn eapi_payload(body: &str) -> Value {
    let params = body.strip_prefix("params=").expect("eapi params body");
    let plain = ncm_crypto::eapi_decrypt(params).unwrap();
    let plain = String::from_utf8(plain).unwrap();
    serde_json::from_str(plain.split("-36cd479b6b5-").nth(1).unwrap()).unwrap()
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
    assert_eq!(payload["unblock"], "true");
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
    assert!(matches!(error, ncm_core::Error::Decode(_)));
}

#[tokio::test]
async fn upstream_code_is_propagated() {
    let (_log, transport) = capture(r#"{"code":400,"msg":"参数错误"}"#);
    let client = client(transport);
    let mut session = session();

    let error = ncm_flows::song::download_url(&client, &mut session, 1, Level::Exhigh, None)
        .await
        .unwrap_err();
    assert!(matches!(error, ncm_core::Error::Api { code: 400, .. }));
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
