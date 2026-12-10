//! Proves the single-crate surface: one client calls PC and Android endpoints,
//! each resolving its source platform from its `PLATFORM` constant, with typed
//! builders, wire encodings, envelope overrides and typed responses.

use std::sync::{Arc, Mutex};

use bytes::Bytes;
use http::{HeaderMap, Response};
use ncm_api::prelude::*;
use ncm_api::{Client, ImmerseType, Level, SearchType};
use ncm_core::EnvelopeId;

#[derive(Clone, Debug)]
struct Captured {
    uri: String,
    headers: HeaderMap,
    body: String,
}

fn capture(body: &'static str) -> (Arc<Mutex<Vec<Captured>>>, ncm_core::MockTransport) {
    let log = Arc::new(Mutex::new(Vec::new()));
    let sink = log.clone();
    let transport = ncm_core::MockTransport::new(move |request| {
        sink.lock().unwrap().push(Captured {
            uri: request.uri().to_string(),
            headers: request.headers().clone(),
            body: String::from_utf8_lossy(request.body()).to_string(),
        });
        Response::new(Bytes::from(body))
    });
    (log, transport)
}

fn client(transport: ncm_core::MockTransport) -> Client {
    let core = ncm_core::Client::builder()
        .base_url("http://127.0.0.1:9")
        .transport(transport)
        .device_id("0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123")
        .build();
    Client::from_core(core)
}

fn eapi_payload(body: &str) -> serde_json::Value {
    let params = body.strip_prefix("params=").expect("params body");
    let plain = ncm_crypto::eapi_decrypt(params).unwrap();
    let plain = String::from_utf8(plain).unwrap();
    serde_json::from_str(plain.split("-36cd479b6b5-").nth(1).unwrap()).unwrap()
}

#[tokio::test]
async fn typed_registration_persists_the_body_token_and_returns_it() {
    use ncm_crypto::{EAPI_KEY, XeapiServerKey, aes128_ecb_encrypt};

    let encrypted = aes128_ecb_encrypt(EAPI_KEY, br#"{"code":200,"token":"anon-token"}"#).unwrap();
    let client = client(ncm_core::MockTransport::new(move |_| {
        Response::new(Bytes::copy_from_slice(&encrypted))
    }));
    client.session().write().unwrap().set_xeapi(XeapiServerKey {
        public_key: [7; 32],
        version: "9.5.61".into(),
        sk: "key".into(),
    });
    let registration = client.register_anonimous().username("fixture");
    assert!(!registration.prepare().unwrap().idempotent);
    let data = registration.execute().await.unwrap().into_result().unwrap();
    assert_eq!(data["token"], "anon-token");
    assert_eq!(
        client.session().read().unwrap().music_u(),
        Some("anon-token")
    );
}

#[tokio::test]
async fn registration_uses_the_request_sessions_device_id() {
    let (log, transport) = capture(r#"{"code":200,"token":"anon-token"}"#);
    let client = client(transport);
    client
        .register_anonimous()
        .envelope(EnvelopeId::Eapi)
        .execute()
        .await
        .unwrap()
        .into_result()
        .unwrap();
    let captured = log.lock().unwrap();
    assert_eq!(
        eapi_payload(&captured[0].body)["username"],
        ncm_crypto::anonymous_username(&client.device_id()),
    );
}

#[tokio::test]
async fn error_payload_shape_keeps_the_api_error_code() {
    let (_, transport) = capture(r#"{"code":301,"msg":"login required","data":{}}"#);
    let response = client(transport)
        .song_url()
        .ids([1])
        .execute()
        .await
        .unwrap();
    assert!(matches!(
        response.into_result(),
        Err(Error::AuthRequired { code: 301 })
    ));
}

#[tokio::test]
async fn csv_params_are_joined() {
    let (log, transport) = capture(r#"{"code":200,"data":[{"id":1,"url":null}]}"#);
    let client = client(transport);

    let response = client
        .song_url()
        .ids([1u64, 2u64, 3u64])
        .br(320000)
        .execute()
        .await
        .unwrap();

    let items = response.into_result().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].id, 1);
    assert!(items[0].url.is_none());

    let captured = log.lock().unwrap();
    assert_eq!(
        captured[0].uri,
        "http://127.0.0.1:9/eapi/song/enhance/player/url"
    );
    let payload = eapi_payload(&captured[0].body);
    assert_eq!(payload["id"], "1,2,3");
    assert_eq!(payload["br"], "320000");
}

#[tokio::test]
async fn android_endpoint_uses_android_fingerprint_without_a_different_client() {
    let (log, transport) = capture(r#"{"code":200,"data":[]}"#);
    let client = client(transport);

    let _ = client
        .song_url_v1()
        .ids([1u64])
        .level(Level::Exhigh)
        .envelope(EnvelopeId::Eapi) // plain JSON response for the mock
        .execute()
        .await
        .unwrap();

    let captured = log.lock().unwrap();
    let request = &captured[0];
    assert_eq!(
        request.uri,
        "http://127.0.0.1:9/eapi/song/enhance/player/url/v1"
    );
    // Platform metadata selected the Android fingerprint even though the
    // client's default platform is PC.
    assert!(
        request.headers["user-agent"]
            .to_str()
            .unwrap()
            .contains("Android"),
        "{:?}",
        request.headers["user-agent"]
    );

    let payload = eapi_payload(&request.body);
    assert_eq!(payload["ids"], "[1]");
    assert_eq!(payload["level"], "exhigh");
    assert_eq!(payload["encodeType"], "flac");
    assert!(payload.get("immerseType").is_none());
    // eapi branches on the client shape: android puts `os=android` in header.
    assert_eq!(payload["header"]["os"], "android");
}

#[tokio::test]
async fn pc_endpoint_uses_pc_fingerprint() {
    let (log, transport) = capture(r#"{"code":200,"data":[{"id":1}]}"#);
    let client = client(transport);

    let _ = client.song_url().ids([1u64]).execute().await.unwrap();

    let captured = log.lock().unwrap();
    assert!(
        captured[0].headers["user-agent"]
            .to_str()
            .unwrap()
            .contains("Windows"),
        "{:?}",
        captured[0].headers["user-agent"]
    );
}

#[tokio::test]
async fn optional_enum_is_omitted_until_set() {
    let (log, transport) = capture(r#"{"code":200,"data":[]}"#);
    let client = client(transport);

    let _ = client
        .song_url_v1()
        .ids([1u64])
        .level(Level::Sky)
        .immerse_type(ImmerseType::C51)
        .envelope(EnvelopeId::Eapi)
        .execute()
        .await
        .unwrap();

    let payload = eapi_payload(&log.lock().unwrap()[0].body);
    assert_eq!(payload["immerseType"], "c51");
    assert_eq!(payload["encodeType"], "flac");
}

#[tokio::test]
async fn comment_type_keyword_is_renamed_to_type_() {
    let (log, transport) = capture(r#"{"code":200,"data":{}}"#);
    let client = client(transport);

    let _ = client
        .comment_add()
        .resource_type(0u64)
        .resource_id(33894312u64)
        .content("hello")
        .header_str("X-antiCheatToken", "test-token")
        .envelope(EnvelopeId::Eapi)
        .execute()
        .await
        .unwrap();

    let payload = eapi_payload(&log.lock().unwrap()[0].body);
    assert_eq!(payload["type"], "0");
    assert_eq!(payload["content"], "hello");
}

#[tokio::test]
async fn enum_param_uses_wire_value() {
    let (log, transport) = capture(r#"{"code":200,"result":{"songCount":1}}"#);
    let client = client(transport);

    let response = client
        .search_get()
        .keyword("海阔天空")
        .search_type(SearchType::Song)
        .limit(30)
        .offset(0)
        .execute()
        .await
        .unwrap();

    assert_eq!(response.code, 200);
    let payload = eapi_payload(&log.lock().unwrap()[0].body);
    assert_eq!(payload["s"], "海阔天空");
    assert_eq!(payload["type"], "1");
    assert_eq!(payload["limit"], "30");
    assert_eq!(payload["offset"], "0");
}

#[tokio::test]
async fn weapi_envelope_adds_csrf_and_enc_sec_key() {
    let (log, transport) = capture(r#"{"code":200,"data":{"account":null}}"#);
    let client = client(transport);
    client
        .session()
        .write()
        .unwrap()
        .set_cookie("__csrf", "csrf-token");

    let _ = client.user_account().execute().await.unwrap();

    let captured = log.lock().unwrap();
    assert_eq!(
        captured[0].uri,
        "http://127.0.0.1:9/weapi/nuser/account/get"
    );
    assert!(captured[0].body.contains("params="));
    assert!(captured[0].body.contains("encSecKey="));
    assert_eq!(
        captured[0].headers[http::header::REFERER],
        "https://music.163.com"
    );
}

#[tokio::test]
async fn builder_is_generic_over_the_base_trait() {
    fn describe<B: ncm_core::RequestBuilder>(builder: &B) -> &'static str {
        builder.label()
    }

    let client = client(ncm_core::MockTransport::json(r#"{"code":200,"data":[]}"#));
    let builder = client.song_url().ids([1u64]);
    assert_eq!(describe(&builder), "song.url");
    assert_eq!(builder.platform(), ncm_core::Platform::Pc);
    assert_eq!(builder.decode(), ncm_core::DecodeKind::Json);

    let boxed: Box<dyn ncm_core::DynRequestBuilder> = Box::new(builder);
    assert_eq!(boxed.label(), "song.url");
    assert_eq!(
        boxed.prepare().unwrap().path,
        "/api/song/enhance/player/url"
    );
}

#[tokio::test]
async fn raw_call_uses_default_platform_and_shares_pipeline() {
    let (log, transport) = capture(r#"{"code":200,"data":{"ok":true}}"#);
    let client = client(transport);

    let raw: ncm_core::ApiResponse<serde_json::Value> = client
        .raw("/api/unknown/endpoint")
        .param("x", "1")
        .envelope(EnvelopeId::Eapi)
        .execute()
        .await
        .unwrap();
    assert_eq!(raw.payload().unwrap()["ok"], true);
    assert_eq!(
        log.lock().unwrap()[0].uri,
        "http://127.0.0.1:9/eapi/unknown/endpoint"
    );
}

#[tokio::test]
async fn anti_cheat_endpoint_requires_a_provider() {
    let client = client(ncm_core::MockTransport::json(r#"{"code":200,"data":{}}"#));

    let error = client
        .comment_add()
        .resource_type(0u64)
        .resource_id(1u64)
        .content("hi")
        .envelope(EnvelopeId::Eapi)
        .execute()
        .await
        .unwrap_err();

    assert!(matches!(error, ncm_core::Error::AntiCheatUnavailable));
}

struct StaticToken;

impl ncm_core::AntiCheatProvider for StaticToken {
    fn token(&self, _kind: ncm_core::AntiCheat) -> Result<String, ncm_core::Error> {
        Ok("provider-token".into())
    }
}

#[tokio::test]
async fn anti_cheat_provider_injects_header() {
    let (log, transport) = capture(r#"{"code":200,"data":{}}"#);
    let core = ncm_core::Client::builder()
        .base_url("http://127.0.0.1:9")
        .transport(transport)
        .device_id("DEV")
        .anti_cheat_provider(StaticToken)
        .build();
    let client = Client::from_core(core);

    let _ = client
        .comment_add()
        .resource_type(0u64)
        .resource_id(1u64)
        .content("x")
        .envelope(EnvelopeId::Eapi)
        .execute()
        .await
        .unwrap();

    assert_eq!(
        log.lock().unwrap()[0].headers["X-antiCheatToken"],
        "provider-token"
    );
}
