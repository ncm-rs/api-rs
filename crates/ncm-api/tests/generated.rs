//! Proves the single-crate surface: one client calls PC and Android endpoints,
//! each resolving its source platform from its `PLATFORM` constant, with typed
//! builders, wire encodings, envelope overrides and typed responses.

use std::sync::{Arc, Mutex};

use bytes::Bytes;
use http::{HeaderMap, Response};
use ncm_api::Client;
#[cfg(feature = "api-song")]
use ncm_api::Level;
#[cfg(feature = "api-search")]
use ncm_api::SearchType;
use ncm_api::prelude::*;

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
        .build();
    Client::from_core(core)
}

fn session() -> ncm_core::Session {
    ncm_core::Session::new("0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123")
}

fn setup(body: &'static str) -> (Arc<Mutex<Vec<Captured>>>, Client, ncm_core::Session) {
    let (log, transport) = capture(body);
    (log, client(transport), session())
}

fn eapi_payload(body: &str) -> serde_json::Value {
    let params = body.strip_prefix("params=").expect("params body");
    let plain = ncm_crypto::eapi_decrypt(params).unwrap();
    let plain = String::from_utf8(plain).unwrap();
    serde_json::from_str(plain.split(ncm_crypto::EAPI_SEP).nth(1).unwrap()).unwrap()
}

#[cfg(feature = "api-login")]
#[test]
fn login_builders_match_upstream_fields_and_replay_safety() {
    let client = Client::new();
    let email = client.login().email("user@example.com").password("digest");
    let email_spec = email.prepare().unwrap();
    assert_eq!(email_spec.path, "/api/w/login");
    assert!(!email_spec.idempotent);
    assert_eq!(email_spec.params["type"], "0");
    assert_eq!(email_spec.params["username"], "user@example.com");
    assert_eq!(email_spec.params["password"], "digest");
    assert_eq!(email_spec.params["rememberLogin"], "true");

    let cellphone = client
        .login_cellphone()
        .phone("13800000000")
        .password("123456");
    let cellphone_spec = cellphone.prepare().unwrap();
    assert_eq!(cellphone_spec.path, "/api/w/login/cellphone");
    assert!(!cellphone_spec.idempotent);
    assert_eq!(cellphone_spec.params["type"], "1");
    assert_eq!(cellphone_spec.params["phone"], "13800000000");
    assert_eq!(cellphone_spec.params["countrycode"], "86");
    assert_eq!(cellphone_spec.params["password"], "123456");
    assert_eq!(cellphone_spec.params["secureCaptcha"], "");

    let code_login = client
        .login_cellphone()
        .phone("13800000000")
        .password("654321")
        .captcha("654321");
    let code_spec = code_login.prepare().unwrap();
    assert_eq!(code_spec.params["password"], "654321");
    assert_eq!(code_spec.params["captcha"], "654321");
}

#[cfg(feature = "api-login")]
#[test]
fn qr_login_builders_use_upstream_paths_and_non_idempotent_polling() {
    let client = Client::new();
    let key_spec = client.login_qr_key().prepare().unwrap();
    assert_eq!(key_spec.path, "/api/login/qrcode/unikey");
    assert_eq!(key_spec.params["type"], 3);

    let check_spec = client.login_qr_check().key("qr-key").prepare().unwrap();
    assert_eq!(check_spec.path, "/api/login/qrcode/client/login");
    assert!(!check_spec.idempotent);
    assert_eq!(check_spec.params["key"], "qr-key");
    assert_eq!(check_spec.params["type"], 3);
}

#[cfg(feature = "api-register")]
#[tokio::test]
async fn typed_registration_returns_the_body_token() {
    use ncm_crypto::{EAPI_KEY, XeapiServerKey, aes128_ecb_encrypt};

    let encrypted = aes128_ecb_encrypt(EAPI_KEY, br#"{"code":200,"token":"anon-token"}"#).unwrap();
    let client = client(ncm_core::MockTransport::new(move |_| {
        Response::new(Bytes::copy_from_slice(&encrypted))
    }));
    let mut session = session();
    session.set_xeapi(XeapiServerKey {
        public_key: [7; 32],
        version: "9.5.61".into(),
        sk: "key".into(),
    });
    let registration = client.register_anonimous().username("fixture");
    assert!(!registration.prepare().unwrap().idempotent);
    let data = registration
        .execute(&mut session)
        .await
        .unwrap()
        .into_result()
        .unwrap();
    assert_eq!(data.token.as_deref(), Some("anon-token"));
    assert!(!session.has_identity());
}

#[cfg(feature = "api-playlist")]
#[tokio::test]
async fn playlist_detail_keeps_negative_privilege_status() {
    let (_, client, mut session) =
        setup(r#"{"code":200,"playlist":{"id":17},"privileges":[{"id":9,"st":-200}]}"#);
    let data = client
        .playlist_detail()
        .playlist_id(17)
        .execute(&mut session)
        .await
        .unwrap()
        .into_result()
        .unwrap();
    let privilege = &data.privileges.as_ref().unwrap()[0];
    assert_eq!(privilege.st.as_ref().unwrap().as_i64(), Some(-200));
}

#[cfg(feature = "api-song")]
#[tokio::test]
async fn error_payload_shape_keeps_the_api_error_code() {
    let (_, client, mut session) = setup(r#"{"code":301,"msg":"login required","data":{}}"#);
    let response = client
        .song_url()
        .ids([1])
        .execute(&mut session)
        .await
        .unwrap();
    assert!(matches!(
        response.into_result(),
        Err(Error::AuthRequired { code: 301 })
    ));
}

#[cfg(feature = "api-song")]
#[tokio::test]
async fn csv_params_are_joined() {
    let (log, client, mut session) = setup(r#"{"code":200,"data":[{"id":1,"url":null}]}"#);

    let response = client
        .song_url()
        .ids([1u64, 2u64, 3u64])
        .br(320000)
        .execute(&mut session)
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
    assert_eq!(payload["ids"], "[1,2,3]");
    assert_eq!(payload["br"], 320000);
}

#[cfg(feature = "api-song")]
#[tokio::test]
async fn android_endpoint_uses_android_fingerprint_without_a_different_client() {
    let (log, client, mut session) = setup(r#"{"code":200,"data":[]}"#);

    let _ = client
        .song_url_v1()
        .ids([1u64])
        .level(Level::Exhigh)
        .envelope(EnvelopeId::Eapi) // plain JSON response for the mock
        .execute(&mut session)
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

#[cfg(feature = "api-song")]
#[tokio::test]
async fn pc_endpoint_uses_pc_fingerprint() {
    let (log, client, mut session) = setup(r#"{"code":200,"data":[{"id":1}]}"#);

    let _ = client
        .song_url()
        .ids([1u64])
        .execute(&mut session)
        .await
        .unwrap();

    let captured = log.lock().unwrap();
    assert_eq!(eapi_payload(&captured[0].body)["br"], 999000);
    assert!(
        captured[0].headers["user-agent"]
            .to_str()
            .unwrap()
            .contains("Windows"),
        "{:?}",
        captured[0].headers["user-agent"]
    );
}

#[cfg(feature = "api-song")]
#[tokio::test]
async fn immersive_audio_defaults_only_for_sky() {
    let (log, client, mut session) = setup(r#"{"code":200,"data":[]}"#);

    let _ = client
        .song_url_v1()
        .ids([1u64])
        .level(Level::Sky)
        .envelope(EnvelopeId::Eapi)
        .execute(&mut session)
        .await
        .unwrap();

    let payload = eapi_payload(&log.lock().unwrap()[0].body);
    assert_eq!(payload["immerseType"], "c51");
    assert_eq!(payload["encodeType"], "flac");
}

#[cfg(feature = "api-song")]
#[tokio::test]
async fn vivid_forces_mp3_even_when_another_encoding_is_requested() {
    let (log, client, mut session) = setup(r#"{"code":200,"data":[]}"#);

    let _ = client
        .song_url_v1()
        .ids([1u64])
        .level(Level::Vivid)
        .encode_type("flac")
        .envelope(EnvelopeId::Eapi)
        .execute(&mut session)
        .await
        .unwrap();

    let payload = eapi_payload(&log.lock().unwrap()[0].body);
    assert_eq!(payload["encodeType"], "mp3");
    assert!(payload.get("immerseType").is_none());
}

#[cfg(feature = "api-comment")]
#[tokio::test]
async fn comment_add_combines_the_resource_type_and_id_before_sealing() {
    let (log, client, mut session) = setup(r#"{"code":200,"data":{}}"#);

    let builder = client
        .comment_add()
        .resource_type(0u64)
        .resource_id("33894312")
        .content("hello")
        .header_str("X-antiCheatToken", "test-token");
    assert!(!builder.prepare().unwrap().idempotent);
    builder
        .envelope(EnvelopeId::Eapi)
        .execute(&mut session)
        .await
        .unwrap();

    let mut payload = eapi_payload(&log.lock().unwrap()[0].body);
    payload.as_object_mut().unwrap().remove("header");
    assert_eq!(
        payload,
        serde_json::json!({
            "threadId": "R_SO_4_33894312", "content": "hello",
            "resourceType": "0", "expressionPicId": "-1", "bubbleId": "-1",
            "checkToken": "test-token"
        })
    );
}

#[cfg(feature = "api-comment")]
#[test]
fn comment_add_rejects_unknown_resource_types_during_preparation() {
    let client = client(ncm_core::MockTransport::new(|_| {
        panic!("unexpected request")
    }));
    for resource_type in [8, u64::MAX] {
        let error = client
            .comment_add()
            .resource_type(resource_type)
            .resource_id("17")
            .content("fixture")
            .prepare()
            .unwrap_err();
        assert!(matches!(error, Error::Build(message) if message.contains("resource_type")));
    }
}

#[cfg(feature = "api-search")]
#[tokio::test]
async fn enum_param_uses_wire_value() {
    let (log, client, mut session) = setup(r#"{"code":200,"result":{"artistCount":1}}"#);

    let response = client
        .search_get()
        .keyword("海阔天空")
        .search_type(SearchType::Artist)
        .limit(7)
        .offset(5)
        .execute(&mut session)
        .await
        .unwrap();

    assert_eq!(response.code, 200);
    let payload = eapi_payload(&log.lock().unwrap()[0].body);
    assert_eq!(payload["s"], "海阔天空");
    assert_eq!(payload["type"], 100);
    assert_eq!(payload["limit"], 7);
    assert_eq!(payload["offset"], 5);
}

#[cfg(feature = "api-playlist")]
#[tokio::test]
async fn playlist_detail_uses_the_upstream_track_limit() {
    let (log, client, mut session) = setup(r#"{"code":200,"playlist":{"id":17}}"#);
    client
        .playlist_detail()
        .playlist_id(17)
        .recent_subscriber_count(2)
        .execute(&mut session)
        .await
        .unwrap();

    let payload = eapi_payload(&log.lock().unwrap()[0].body);
    assert_eq!(payload["id"], "17");
    assert_eq!(payload["n"], 100000);
    assert_eq!(payload["s"], "2");
}

#[cfg(feature = "api-song")]
#[tokio::test]
async fn vivid_download_uses_the_upstream_platform_and_user_agent() {
    let (log, client, mut session) =
        setup(r#"{"code":200,"data":{"id":9,"url":"https://media.invalid/9"}}"#);
    session.set_cookie("os", "pc");
    session.set_cookie("appver", "old-version");
    client
        .song_download_url()
        .song_id(9)
        .level(Level::Vivid)
        .execute(&mut session)
        .await
        .unwrap();

    let captured = log.lock().unwrap();
    assert_eq!(captured.len(), 1);
    assert_eq!(
        captured[0].headers[http::header::USER_AGENT],
        "NeteaseMusic 9.0.90/5038 (iPhone; iOS 16.2; zh_CN)"
    );
    let cookie = captured[0].headers[http::header::COOKIE].to_str().unwrap();
    assert!(cookie.contains("os=android"), "{cookie}");
    assert!(cookie.contains("appver=9.5.61"), "{cookie}");
    assert!(!cookie.contains("old-version"), "{cookie}");
    let payload = eapi_payload(&captured[0].body);
    assert_eq!(payload["header"]["os"], "android");
    assert_eq!(payload["header"]["appver"], "9.5.61");
    assert_eq!(session.cookies["os"], "pc");
    assert_eq!(session.cookies["appver"], "old-version");
}

#[cfg(all(feature = "api-playlist", feature = "api-search"))]
#[test]
fn numeric_zero_uses_upstream_falsy_defaults() {
    let playlist = Client::new()
        .playlist_detail()
        .playlist_id(17)
        .recent_subscriber_count(0)
        .prepare()
        .unwrap();
    assert_eq!(playlist.params["s"], 8);

    let search = Client::new()
        .search_get()
        .keyword("fixture")
        .search_type(SearchType::Song)
        .limit(0)
        .offset(0)
        .prepare()
        .unwrap();
    assert_eq!(search.params["limit"], 30);
}

#[cfg(feature = "api-user")]
#[tokio::test]
async fn weapi_envelope_adds_csrf_and_enc_sec_key() {
    let (log, client, mut session) = setup(r#"{"code":200,"data":{"account":null}}"#);
    session.set_cookie("__csrf", "csrf-token");

    let _ = client.user_account().execute(&mut session).await.unwrap();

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

#[cfg(feature = "api-song")]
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
    let (log, client, mut session) = setup(r#"{"code":200,"data":{"ok":true}}"#);

    let raw: ncm_core::ApiResponse<serde_json::Value> = client
        .raw("/api/unknown/endpoint")
        .param("x", "1")
        .envelope(EnvelopeId::Eapi)
        .execute(&mut session)
        .await
        .unwrap();
    assert_eq!(raw.payload().unwrap()["ok"], true);
    let calls = log.lock().unwrap();
    let request = &calls[0];
    assert_eq!(request.uri, "http://127.0.0.1:9/eapi/unknown/endpoint");
    assert!(
        request.headers[http::header::USER_AGENT]
            .to_str()
            .unwrap()
            .contains("Windows")
    );
    assert_eq!(eapi_payload(&request.body)["x"], "1");
}

#[cfg(feature = "api-comment")]
#[tokio::test]
async fn anti_cheat_endpoint_requires_a_provider() {
    let client = client(ncm_core::MockTransport::json(r#"{"code":200,"data":{}}"#));
    let mut session = session();

    let error = client
        .comment_add()
        .resource_type(0u64)
        .resource_id("1")
        .content("hi")
        .envelope(EnvelopeId::Eapi)
        .execute(&mut session)
        .await
        .unwrap_err();

    assert!(matches!(error, ncm_core::Error::AntiCheatUnavailable));
}

#[cfg(feature = "api-comment")]
struct StaticToken;

#[cfg(feature = "api-comment")]
impl ncm_core::CheckTokenStore for StaticToken {
    fn token<'a>(
        &'a self,
        _kind: ncm_core::AntiCheat,
    ) -> ncm_core::BoxFuture<'a, Result<Option<String>, ncm_core::Error>> {
        Box::pin(async { Ok(Some("provider-token".into())) })
    }
}

#[cfg(feature = "api-comment")]
#[tokio::test]
async fn check_token_store_injects_header() {
    let (log, transport) = capture(r#"{"code":200,"data":{}}"#);
    let core = ncm_core::Client::builder()
        .base_url("http://127.0.0.1:9")
        .transport(transport)
        .check_token_store(StaticToken)
        .build();
    let client = Client::from_core(core);
    let mut session = session();

    let _ = client
        .comment_add()
        .resource_type(0u64)
        .resource_id("1")
        .content("x")
        .envelope(EnvelopeId::Eapi)
        .execute(&mut session)
        .await
        .unwrap();

    assert_eq!(
        log.lock().unwrap()[0].headers["X-antiCheatToken"],
        "provider-token"
    );
}

#[cfg(feature = "api-comment")]
#[tokio::test]
async fn fixed_policy_goes_to_body_and_header() {
    let (log, transport) = capture(r#"{"code":200,"data":{}}"#);
    let core = ncm_core::Client::builder()
        .base_url("http://127.0.0.1:9")
        .transport(transport)
        .build();
    let client = Client::from_core(core);
    let mut session = session();

    let _ = client
        .comment_add()
        .resource_type(0u64)
        .resource_id("1")
        .content("x")
        .anticheat(ncm_core::CheckTokenPolicy::Fixed("fixed-token".into()))
        .envelope(EnvelopeId::Eapi)
        .execute(&mut session)
        .await
        .unwrap();

    let log = log.lock().unwrap();
    assert_eq!(log[0].headers["X-antiCheatToken"], "fixed-token");
    assert_eq!(eapi_payload(&log[0].body)["checkToken"], "fixed-token");
}

#[cfg(feature = "api-comment")]
#[tokio::test]
async fn per_call_policy_overrides_and_reaches_body() {
    let (log, transport) = capture(r#"{"code":200,"data":{}}"#);
    let client = client(transport);
    let mut session = session();

    let _ = client
        .comment_add()
        .resource_type(0u64)
        .resource_id("1")
        .content("x")
        .anticheat(ncm_core::CheckTokenPolicy::Fixed("call-token".into()))
        .envelope(EnvelopeId::Eapi)
        .execute(&mut session)
        .await
        .unwrap();

    let log = log.lock().unwrap();
    assert_eq!(log[0].headers["X-antiCheatToken"], "call-token");
    assert_eq!(eapi_payload(&log[0].body)["checkToken"], "call-token");
}

#[cfg(feature = "api-comment")]
#[tokio::test]
async fn none_policy_suppresses_required_token() {
    let (log, transport) = capture(r#"{"code":200,"data":{}}"#);
    let core = ncm_core::Client::builder()
        .base_url("http://127.0.0.1:9")
        .transport(transport)
        .check_token_store(StaticToken)
        .build();
    let client = Client::from_core(core);
    let mut session = session();

    let _ = client
        .comment_add()
        .resource_type(0u64)
        .resource_id("1")
        .content("x")
        .anticheat(ncm_core::CheckTokenPolicy::None)
        .envelope(EnvelopeId::Eapi)
        .execute(&mut session)
        .await
        .unwrap();

    let log = log.lock().unwrap();
    assert!(!log[0].headers.contains_key("X-antiCheatToken"));
    assert!(eapi_payload(&log[0].body).get("checkToken").is_none());
}

#[cfg(feature = "api-comment")]
#[tokio::test]
async fn random_policy_is_stable_per_client() {
    let (log, transport) = capture(r#"{"code":200,"data":{}}"#);
    let client = client(transport);
    let mut session = session();

    for _ in 0..2 {
        let _ = client
            .comment_add()
            .resource_type(0u64)
            .resource_id("1")
            .content("x")
            .anticheat(ncm_core::CheckTokenPolicy::Random)
            .envelope(EnvelopeId::Eapi)
            .execute(&mut session)
            .await
            .unwrap();
    }

    let log = log.lock().unwrap();
    let first = log[0].headers["X-antiCheatToken"].to_str().unwrap();
    let second = log[1].headers["X-antiCheatToken"].to_str().unwrap();
    assert_eq!(first, second);
    assert_eq!(first.len(), 64);
    assert!(first.bytes().all(|byte| byte.is_ascii_hexdigit()));
}

#[cfg(feature = "api-comment")]
#[tokio::test]
async fn web_policy_strips_app_device_cookies() {
    let (log, transport) = capture(r#"{"code":200,"data":{}}"#);
    let core = ncm_core::Client::builder()
        .base_url("http://127.0.0.1:9")
        .transport(transport)
        .check_token_store(StaticToken)
        .build();
    let client = Client::from_core(core);
    let mut session = session();
    session.set_cookie("deviceId", "app-device");
    session.set_cookie("os", "android");
    session.set_cookie("channel", "netease");

    let _ = client
        .comment_add()
        .resource_type(0u64)
        .resource_id("1")
        .content("x")
        .anticheat(ncm_core::CheckTokenPolicy::Web)
        .envelope(EnvelopeId::Eapi)
        .execute(&mut session)
        .await
        .unwrap();

    let log = log.lock().unwrap();
    let cookie = log[0].headers[http::header::COOKIE].to_str().unwrap();
    for name in ["deviceId=", "os=", "channel="] {
        assert!(!cookie.contains(name), "unexpected {name} in {cookie}");
    }
    assert!(cookie.contains("__remember_me=true"));
}
