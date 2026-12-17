use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Waker};

use bytes::Bytes;
use http::{HeaderMap, HeaderValue, Response, StatusCode};
use ncm_core::{
    AntiCheat, ApiResponse, BoxFuture, CallSpec, CheckTokenStore, Client, Clock, DecodeKind,
    EnvelopeId, EnvelopeRef, Error, MockTransport, ParamsMap, RequestParams, Rng, Session,
    SessionStore, Transport, TransportError,
};
use ncm_crypto::{EAPI_KEY, XeapiServerKey, aes128_ecb_encrypt, eapi_decrypt};
use serde_json::{Value, json};
use tokio::sync::{Notify, mpsc, oneshot};

#[derive(Debug)]
struct FixedClock(u64);
impl Clock for FixedClock {
    fn now_ms(&self) -> u64 {
        self.0
    }
}

#[derive(Debug)]
struct ZeroRng;
impl Rng for ZeroRng {
    fn fill(&self, buf: &mut [u8]) {
        buf.fill(0);
    }
}

#[derive(Clone, Debug)]
struct Captured {
    method: String,
    uri: String,
    headers: HeaderMap,
    body: Bytes,
}

fn capture() -> (Arc<Mutex<Vec<Captured>>>, MockTransport) {
    let log = Arc::new(Mutex::new(Vec::new()));
    let sink = log.clone();
    let transport = MockTransport::new(move |req| {
        sink.lock().unwrap().push(Captured {
            method: req.method().to_string(),
            uri: req.uri().to_string(),
            headers: req.headers().clone(),
            body: req.body().clone(),
        });
        let mut response = Response::new(Bytes::from(
            r#"{"code":200,"data":{"ok":true},"extra_field":1}"#,
        ));
        response.headers_mut().insert(
            http::header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        response
    });
    (log, transport)
}

fn spec(path: &str, envelope: EnvelopeId, params: &[(&str, &str)]) -> CallSpec {
    CallSpec {
        label: std::borrow::Cow::Borrowed("test"),
        path: std::borrow::Cow::Owned(path.to_string()),
        method: http::Method::POST,
        envelope: Some(EnvelopeRef::Id(envelope)),
        platform: None,
        host: ncm_core::RequestHost::Envelope,
        params: params
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).into()))
            .collect(),
        cookie_overrides: Default::default(),
        strip_app_cookies: false,
        headers: HeaderMap::new(),
        decode: DecodeKind::Json,
        anti_cheat: AntiCheat::None,
        check_token_policy: None,
        idempotent: true,
    }
}

fn client(transport: impl Transport) -> Client {
    Client::builder()
        .base_url("http://127.0.0.1:9")
        .transport(transport)
        .clock(FixedClock(1_700_000_000_000))
        .rng(ZeroRng)
        .build()
}

fn session() -> Session {
    Session::new("0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123")
}

fn eapi_payload(body: &[u8]) -> Value {
    let form = std::str::from_utf8(body).unwrap();
    let plain = eapi_decrypt(form.strip_prefix("params=").unwrap()).unwrap();
    let plain = std::str::from_utf8(&plain).unwrap();
    serde_json::from_str(plain.split(ncm_crypto::EAPI_SEP).nth(1).unwrap()).unwrap()
}

#[tokio::test]
async fn eapi_pipeline_seals_headers_and_decodes() {
    let (log, transport) = capture();
    let client = client(transport);
    let mut session = session();

    let response: ApiResponse<serde_json::Value> = client
        .handle()
        .execute(
            &mut session,
            spec(
                "/api/song/enhance/player/url/v1",
                EnvelopeId::Eapi,
                &[("ids", "[33894312]"), ("level", "exhigh")],
            ),
        )
        .await
        .unwrap();

    assert_eq!(response.code, 200);
    assert_eq!(response.payload().unwrap()["ok"], true);
    assert_eq!(response.extra["extra_field"], 1);

    let captured = log.lock().unwrap();
    let req = &captured[0];
    assert_eq!(req.method, "POST");
    assert_eq!(
        req.uri,
        "http://127.0.0.1:9/eapi/song/enhance/player/url/v1"
    );

    let json = eapi_payload(&req.body);
    assert_eq!(json["ids"], "[33894312]");
    assert_eq!(json["header"]["deviceId"], session.device_id);
    assert_eq!(json["header"]["os"], "pc");
    assert!(
        json["header"]["requestId"]
            .as_str()
            .unwrap()
            .starts_with("1700000000000_")
    );
}

const WIRE_FORM: &str = concat!(
    "array=%5B7%2C2%2C7%5D&big=18446744073709551615&flag=false&int=-17",
    "&literal=%5Btrue%5D&nothing=null&object=%7B%22n%22%3A2%2C%22x%22%3A%22a%20b%22%7D",
    "&text=%20%2B%26%3D%E9%9B%AA",
);

#[tokio::test]
async fn osx_eapi_uses_imported_login_fields_and_respects_an_explicit_user_agent() {
    use http::header;
    use ncm_core::{Platform, Profile, RequestHost};

    const MAC_UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";
    const IPHONE_UA: &str = "NeteaseMusic 9.0.90/5038 (iPhone; iOS 16.2; zh_CN)";
    for (session_os, custom_ua, expected_os, expected_ua) in [
        (None, None, "osx", MAC_UA),
        (Some("android"), None, "android", IPHONE_UA),
        (
            Some("android"),
            Some("host-supplied-ua"),
            "android",
            "host-supplied-ua",
        ),
    ] {
        let mut profile = Profile::osx();
        profile.clientlog_host = "https://classic.invalid".into();
        if let Some(ua) = custom_ua {
            profile.user_agent = ua;
        }
        let mut session = session();
        session.set_cookie("MUSIC_U", "token+1=/");
        session.set_cookie("deviceId", "login+device");
        session.set_cookie("appver", "login-version");
        if let Some(os) = session_os {
            session.set_cookie("os", os);
        }
        let (captured, transport) = capture();
        let client = Client::builder()
            .profile(profile)
            .transport(transport)
            .build();
        let mut call = spec("/api/feedback/weblog", EnvelopeId::Eapi, &[("logs", "[]")]);
        call.platform = Some(Platform::Osx);
        call.host = RequestHost::ClientLog;
        call.idempotent = false;
        client.handle().send(&mut session, call).await.unwrap();
        let captured = captured.lock().unwrap();
        let req = &captured[0];
        assert_eq!(req.uri, "https://classic.invalid/eapi/feedback/weblog");
        assert_eq!(req.headers[header::USER_AGENT], expected_ua);
        let cookie = req.headers[header::COOKIE].to_str().unwrap();
        assert!(cookie.split("; ").any(|v| v == "MUSIC_U=token%2B1%3D%2F"));
        assert!(cookie.split("; ").any(|v| v == "deviceId=login%2Bdevice"));
        let payload = eapi_payload(&req.body);
        assert_eq!(payload["header"]["os"], expected_os);
        assert_eq!(payload["header"]["appver"], "login-version");
        assert_eq!(payload["header"]["deviceId"], "login+device");
        assert_eq!(payload["header"]["MUSIC_U"], "token+1=/");
    }
}

#[tokio::test]
async fn osx_eapi_web_cookie_shape_drops_app_device_fields() {
    use http::header;
    use ncm_core::{Platform, Profile, RequestHost};

    let mut profile = Profile::osx();
    profile.clientlog_host = "https://classic.invalid".into();
    let mut session = session();
    session.set_cookie("MUSIC_U", "token");
    session.set_cookie("deviceId", "app-device");
    session.set_cookie("appver", "9.9.9");
    session.set_cookie("os", "android");
    let (captured, transport) = capture();
    let client = Client::builder()
        .profile(profile)
        .transport(transport)
        .build();
    let mut call = spec("/api/feedback/weblog", EnvelopeId::Eapi, &[("logs", "[]")]);
    call.platform = Some(Platform::Osx);
    call.host = RequestHost::ClientLog;
    call.strip_app_cookies = true;
    call.idempotent = false;
    client.handle().send(&mut session, call).await.unwrap();

    let captured = captured.lock().unwrap();
    let cookie = captured[0].headers[header::COOKIE].to_str().unwrap();
    for field in ["deviceId=", "appver=", "os="] {
        assert!(!cookie.contains(field), "unexpected {field} in {cookie}");
    }
    assert!(cookie.contains("MUSIC_U=token"));
}

struct SlowTokenStore {
    started: Arc<Notify>,
    release: Arc<Notify>,
}

impl CheckTokenStore for SlowTokenStore {
    fn token<'a>(&'a self, _kind: AntiCheat) -> BoxFuture<'a, Result<Option<String>, Error>> {
        Box::pin(async move {
            self.started.notify_one();
            self.release.notified().await;
            Ok(Some("late-token".into()))
        })
    }
}

#[tokio::test]
async fn token_store_wait_does_not_send_after_session_replacement() {
    let started = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let (captured, transport) = capture();
    let client = Client::builder()
        .base_url("http://127.0.0.1:9")
        .transport(transport)
        .check_token_store(SlowTokenStore {
            started: started.clone(),
            release: release.clone(),
        })
        .build();
    let store = SessionStore::new(session());
    let store_for_task = store.clone();
    let mut call = spec("/api/comment/add", EnvelopeId::Eapi, &[("x", "y")]);
    call.anti_cheat = AntiCheat::Android;
    let pending = tokio::spawn(async move {
        client
            .handle()
            .send_store(&store_for_task, call)
            .await
            .map(|_| ())
    });

    started.notified().await;
    store.replace(session());
    release.notify_one();
    let result = pending.await.unwrap();
    assert!(matches!(result, Err(Error::SessionChanged)));
    assert!(captured.lock().unwrap().is_empty());
}

const WIRE_SESSION_KEY: [u8; 16] = [8; 16];

#[cfg(feature = "ncbl")]
#[tokio::test]
async fn ncbl_multipart_uses_the_upload_origin_and_unmodified_session_cookie() {
    use http::header;
    use ncm_core::{Profile, RequestHost};

    const PATH: &str = "/api/clientlog/encrypt/upload?multiupload=true";
    const META: &str = r#"{"version":"3.1.35"}"#;
    const RECORD: &str = "event\u{1}中文\n";
    const COOKIE: &str = "MUSIC_U=token+1=/; WEVNSM=1.0.0; os=pc";
    const BOUNDARY: &str = "00000000000040008000000000000000";
    let payload =
        ncm_crypto::ncbl::seal(META.as_bytes(), RECORD.as_bytes(), [0; 32], [0; 16], 0).unwrap();
    let mut expected = format!(
        "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"op_12345_0_17\"\r\nContent-Type: multipart/form-data\r\n\r\n"
    ).into_bytes();
    expected.extend_from_slice(&payload);
    expected.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());
    let mut profile = Profile::pc();
    profile.clientlog3_host = "https://fixture.invalid/logs/".into();
    assert_eq!(profile.eapi_host, Profile::pc().eapi_host);
    assert_eq!(profile.clientlog_host, Profile::pc().clientlog_host);
    for (profile, base_url, host, expected_origin) in [
        (
            Profile::pc(),
            None,
            RequestHost::ClientLog3,
            "https://clientlog3.music.163.com",
        ),
        (
            profile.clone(),
            None,
            RequestHost::Envelope,
            "https://fixture.invalid/logs",
        ),
        (
            profile,
            Some("http://127.0.0.1:9/"),
            RequestHost::ClientLog3,
            "http://127.0.0.1:9",
        ),
    ] {
        let (captured, transport) = capture();
        let mut builder = Client::builder()
            .profile(profile)
            .transport(transport)
            .rng(ZeroRng);
        if let Some(base_url) = base_url {
            builder = builder.base_url(base_url);
        }
        let client = builder.build();
        let mut session = session();
        session.set_cookie("extra", "must-stay-in-session");
        client
            .raw(PATH)
            .envelope(EnvelopeId::Ncbl)
            .host(host)
            .param("meta", META)
            .param("record", RECORD)
            .param("file_name", "op_12345_0_17")
            .param("cookie", COOKIE)
            .param("app_version", "3.1.35")
            .execute_raw(&mut session)
            .await
            .unwrap();
        let captured = captured.lock().unwrap();
        assert_eq!(captured.len(), 1);
        let req = &captured[0];
        assert_eq!(req.method, "POST");
        assert_eq!(req.uri, format!("{expected_origin}{PATH}"));
        assert_eq!(req.headers[header::COOKIE], COOKIE);
        assert!(req.headers[header::COOKIE].is_sensitive());
        assert_eq!(
            req.headers[header::USER_AGENT],
            "Mozilla/5.0 (Windows NT 10.0; WOW64) AppleWebKit/537.36 (KHTML, like Gecko) Safari/537.36 Chrome/91.0.4472.164 NeteaseMusicDesktop/3.1.35"
        );
        assert_eq!(req.headers[header::REFERER], "https://music.163.com/di");
        assert_eq!(req.headers[header::ACCEPT_ENCODING], "gzip,deflate");
        assert_eq!(req.headers[header::ACCEPT_LANGUAGE], "zh-CN,zh;q=0.8");
        assert_eq!(
            req.headers[header::CONTENT_TYPE],
            format!("multipart/form-data; boundary={BOUNDARY}")
        );
        assert_eq!(
            req.headers[header::CONTENT_LENGTH],
            req.body.len().to_string()
        );
        assert_eq!(req.body.as_ref(), expected);
    }
}

#[cfg(feature = "ncbl")]
#[tokio::test]
async fn ncbl_rejects_invalid_filenames_before_dispatch() {
    let client = client(MockTransport::new(|_| {
        panic!("invalid multipart filename reached transport")
    }));
    let mut session = session();
    for name in ["", "two\"names", "bad\r\nname", "trailing\\"] {
        let error = client
            .raw("/api/clientlog/encrypt/upload?multiupload=true")
            .envelope(EnvelopeId::Ncbl)
            .param("meta", "{}")
            .param("record", "log")
            .param("file_name", name)
            .param("cookie", "MUSIC_U=test")
            .param("app_version", "3.1.35")
            .execute_raw(&mut session)
            .await
            .unwrap_err();
        assert!(matches!(error, Error::Build(_)));
    }
}

fn assert_wire_params(envelope: EnvelopeId, body: &[u8], expected: &Value) {
    use base64::Engine;
    use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};

    let form = std::str::from_utf8(body).unwrap();
    match envelope {
        EnvelopeId::Plain => assert_eq!(form, WIRE_FORM),
        EnvelopeId::Weapi => {
            let (params, _) = form
                .strip_prefix("params=")
                .unwrap()
                .split_once("&encSecKey=")
                .unwrap();
            let params = params
                .replace("%2B", "+")
                .replace("%2F", "/")
                .replace("%3D", "=");
            // ZeroRng selects the first base62 character for each secret-key byte.
            let inner = ncm_crypto::weapi_open_outer(&params, &[b'0'; 16]).unwrap();
            let ciphertext = STANDARD.decode(inner).unwrap();
            let plain = ncm_crypto::aes128_cbc_decrypt(
                ncm_crypto::PRESET_KEY,
                ncm_crypto::WEAPI_IV,
                &ciphertext,
            )
            .unwrap();
            let mut payload: Value = serde_json::from_slice(&plain).unwrap();
            assert_eq!(
                payload.as_object_mut().unwrap().remove("csrf_token"),
                Some(json!(""))
            );
            assert_eq!(&payload, expected);
        }
        EnvelopeId::Eapi => {
            let mut payload = eapi_payload(body);
            assert!(
                payload
                    .as_object_mut()
                    .unwrap()
                    .remove("header")
                    .unwrap()
                    .is_object()
            );
            assert_eq!(&payload, expected);
        }
        EnvelopeId::Xeapi => {
            let (c, _) = form.strip_prefix("C=").unwrap().split_once('&').unwrap();
            let ciphertext = URL_SAFE_NO_PAD.decode(c).unwrap();
            let masked = ncm_crypto::aes128_ecb_decrypt(&WIRE_SESSION_KEY, &ciphertext).unwrap();
            let inner = ncm_crypto::xeapi_mid_untransform(&masked).unwrap();
            let plain =
                ncm_crypto::aes256_ecb_decrypt(&ncm_crypto::XEAPI_STATIC_KEY, &inner).unwrap();
            let payload: Value = serde_json::from_slice(&plain).unwrap();
            assert_eq!(payload["content"], WIRE_FORM);
        }
        #[cfg(feature = "ncbl")]
        EnvelopeId::Ncbl => unreachable!("NCBL uploads carry a binary multipart file"),
    }
}

#[tokio::test]
async fn call_spec_and_raw_params_preserve_wire_types_for_form_envelopes() {
    let expected = json!({
        "array": [7, 2, 7], "big": u64::MAX, "flag": false, "int": -17,
        "literal": "[true]", "nothing": null, "object": {"n": 2, "x": "a b"}, "text": " +&=雪",
    });
    for envelope in [
        EnvelopeId::Plain,
        EnvelopeId::Weapi,
        EnvelopeId::Eapi,
        EnvelopeId::Xeapi,
    ] {
        let mut params: ParamsMap = serde_json::from_value(expected.clone()).unwrap();
        let expected = expected.clone();
        let mut state = session();
        let json = br#"{"code":200}"#;
        let response = if envelope == EnvelopeId::Xeapi {
            state.set_xeapi(XeapiServerKey {
                public_key: [7; 32],
                version: "fixture".into(),
                sk: "fixture".into(),
            });
            state.xeapi.as_mut().unwrap().session_key = Some(WIRE_SESSION_KEY);
            Bytes::from(aes128_ecb_encrypt(EAPI_KEY, json).unwrap())
        } else {
            Bytes::from_static(json)
        };
        let client = client(MockTransport::new(move |request| {
            assert_wire_params(envelope, request.body(), &expected);
            Response::new(response.clone())
        }));

        let mut call = spec("/api/wire", envelope, &[]);
        call.params = params.encode().unwrap();
        client.handle().send(&mut state, call).await.unwrap();
        params.remove("flag");
        client
            .raw("/api/wire")
            .envelope(envelope)
            .params(params)
            .param("flag", false)
            .execute_raw(&mut state)
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn legacy_string_map_keeps_json_looking_fields_as_strings() {
    use std::collections::BTreeMap;

    let params: BTreeMap<String, String> = BTreeMap::from([
        ("flag".into(), "false".into()),
        ("ids".into(), "[1,2]".into()),
    ]);
    let (log, transport) = capture();
    let client = client(transport);
    let mut state = session();
    let mut call = spec("/api/strings", EnvelopeId::Eapi, &[]);
    call.params = params.encode().unwrap();
    client.handle().send(&mut state, call).await.unwrap();
    client
        .raw("/api/strings")
        .envelope(EnvelopeId::Eapi)
        .params(params)
        .execute_raw(&mut state)
        .await
        .unwrap();

    let captured = log.lock().unwrap();
    assert_eq!(captured.len(), 2);
    for request in captured.iter() {
        let payload = eapi_payload(&request.body);
        assert_eq!(payload["flag"], "false");
        assert_eq!(payload["ids"], "[1,2]");
    }
}

#[tokio::test]
async fn envelope_override_rewrites_host_prefix_and_body() {
    let (log, transport) = capture();
    let client = client(transport);
    let mut session = session();

    let mut call = spec(
        "/api/song/enhance/player/url",
        EnvelopeId::Eapi,
        &[("id", "1")],
    );
    call.envelope = Some(ncm_core::EnvelopeRef::Id(EnvelopeId::Weapi));

    let _: ApiResponse<serde_json::Value> =
        client.handle().execute(&mut session, call).await.unwrap();

    let captured = log.lock().unwrap();
    let req = &captured[0];
    assert_eq!(req.uri, "http://127.0.0.1:9/weapi/song/enhance/player/url");
    let body = std::str::from_utf8(&req.body).unwrap();
    assert!(body.contains("params="));
    assert!(body.contains("encSecKey="));
}

#[tokio::test]
async fn xeapi_response_is_decrypted() {
    // xeapi responses are always AES-128-ECB(eapiKey) over the JSON body.
    let body = br#"{"code":200,"data":{"url":"http://cdn/x.mp3"}}"#;
    // xeapi responses are raw ciphertext bytes, not hex.
    let encrypted = aes128_ecb_encrypt(EAPI_KEY, body).unwrap();
    let transport = MockTransport::new(move |_| Response::new(Bytes::from(encrypted.clone())));
    let client = client(transport);
    let mut session = Session::new("DEV");
    session.set_xeapi(XeapiServerKey {
        public_key: [7u8; 32],
        version: "9.5.61".into(),
        sk: "sk".into(),
    });

    let response: ApiResponse<serde_json::Value> = client
        .handle()
        .execute(
            &mut session,
            spec(
                "/api/song/enhance/player/url/v1",
                EnvelopeId::Xeapi,
                &[("ids", "[1]")],
            ),
        )
        .await
        .unwrap();

    assert_eq!(response.payload().unwrap()["url"], "http://cdn/x.mp3");
}

#[tokio::test]
async fn xeapi_request_has_c_s_r_fields() {
    let (log, transport) = capture();
    let client = client(transport);
    let mut session = session();
    session.set_xeapi(XeapiServerKey {
        public_key: [7u8; 32],
        version: "9.5.61".into(),
        sk: "sk".into(),
    });

    // The capture transport returns plain JSON, so decoding the xeapi
    // response necessarily fails; the request has already been sent.
    let _ = client
        .handle()
        .execute::<serde_json::Value>(
            &mut session,
            spec(
                "/api/song/enhance/player/url/v1",
                EnvelopeId::Xeapi,
                &[("ids", "[1]")],
            ),
        )
        .await;

    let captured = log.lock().unwrap();
    let req = &captured[0];
    let body = std::str::from_utf8(&req.body).unwrap();
    assert!(body.contains("C="));
    assert!(body.contains("&S="));
    assert!(body.contains("&R="));
    assert_eq!(req.headers["X-Client-Enc-State"], "ENCRYPTED");
    assert_eq!(req.headers["x-aeapi"], "true");
    assert_eq!(req.headers["x-deviceid"], session.device_id);
}

#[tokio::test]
async fn raw_call_reuses_the_pipeline() {
    let (log, transport) = capture();
    let client = client(transport);
    let mut session = session();

    let response: ApiResponse<serde_json::Value> = client
        .raw("/api/not/in/the/registry")
        .param("foo", "bar")
        .execute(&mut session)
        .await
        .unwrap();

    assert_eq!(response.code, 200);
    let captured = log.lock().unwrap();
    assert_eq!(
        captured[0].uri,
        "http://127.0.0.1:9/eapi/not/in/the/registry"
    );
    assert!(
        captured[0].headers["cookie"]
            .to_str()
            .unwrap()
            .contains("deviceId=")
    );
}

#[tokio::test]
async fn raw_call_rejects_absolute_urls() {
    let client = client(MockTransport::json("{}"));
    let mut session = session();
    let error = client
        .raw("https://evil.example/steal")
        .execute::<serde_json::Value>(&mut session)
        .await
        .unwrap_err();
    assert!(matches!(error, ncm_core::Error::Build(_)));
}

#[tokio::test]
async fn api_code_is_not_http_status() {
    let transport = MockTransport::new(|_| {
        let mut response = Response::new(Bytes::from(r#"{"code":301,"msg":"need login"}"#));
        *response.status_mut() = StatusCode::OK;
        response
    });
    let client = client(transport);
    let mut session = session();
    let response: ApiResponse<serde_json::Value> = client
        .handle()
        .execute(
            &mut session,
            spec("/api/user/account", EnvelopeId::Eapi, &[]),
        )
        .await
        .unwrap();
    assert!(!response.is_ok());
    assert!(matches!(
        response.into_result(),
        Err(ncm_core::Error::AuthRequired { code: 301 })
    ));
}

#[tokio::test]
async fn cookie_jar_learns_music_u() {
    let login = MockTransport::new(|_| {
        let mut response = Response::new(Bytes::from(r#"{"code":200,"data":{}}"#));
        response.headers_mut().append(
            http::header::SET_COOKIE,
            HeaderValue::from_static("MUSIC_U=token123; Path=/; HttpOnly"),
        );
        response
    });
    let client = client(login);
    let mut session = session();
    let _: ApiResponse<serde_json::Value> = client
        .handle()
        .execute(&mut session, spec("/api/login", EnvelopeId::Eapi, &[]))
        .await
        .unwrap();
    assert_eq!(
        session.cookies.get("MUSIC_U").map(String::as_str),
        Some("token123")
    );
}

#[tokio::test]
async fn independent_sessions_do_not_share_cookies() {
    let login = MockTransport::new(|_| {
        let mut response = Response::new(Bytes::from(r#"{"code":200,"data":{}}"#));
        response.headers_mut().append(
            http::header::SET_COOKIE,
            HeaderValue::from_static("MUSIC_U=token123; Path=/; HttpOnly"),
        );
        response
    });
    let client = client(login);
    let mut first = session();
    let second = Session::new("SECOND");

    let _: ApiResponse<serde_json::Value> = client
        .handle()
        .execute(&mut first, spec("/api/login", EnvelopeId::Eapi, &[]))
        .await
        .unwrap();

    assert!(first.has_identity());
    assert!(!second.has_identity());
    assert!(second.cookies.is_empty());
}

fn handshake_body() -> Bytes {
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD;
    use ncm_crypto::{XEAPI_STATIC_KEY, aes256_ecb_encrypt, xeapi_sign};

    let public = [7u8; 32];
    let payload = format!(
        r#"{{"publicKey":"{}","version":"9.5.61","sk":"sk"}}"#,
        STANDARD.encode(public)
    );
    let encrypted =
        STANDARD.encode(aes256_ecb_encrypt(&XEAPI_STATIC_KEY, payload.as_bytes()).unwrap());
    let timestamp = "1700000000000";
    let nonce = "0000000000000000";
    let signature = xeapi_sign(timestamp, nonce).unwrap();
    serde_json::json!({
        "code": 200,
        "data": {
            "encryptedData": encrypted,
            "timestamp": timestamp,
            "signature": signature,
        }
    })
    .to_string()
    .into()
}

#[tokio::test]
async fn xeapi_handshake_populates_session() {
    let body = handshake_body();
    let log = Arc::new(Mutex::new(Vec::<Captured>::new()));
    let sink = log.clone();
    let transport = MockTransport::new(move |request| {
        sink.lock().unwrap().push(Captured {
            method: request.method().to_string(),
            uri: request.uri().to_string(),
            headers: request.headers().clone(),
            body: request.body().clone(),
        });
        Response::new(body.clone())
    });

    let client = client(transport);
    let mut session = Session::new("DEV");

    client.ensure_xeapi(&mut session).await.unwrap();

    let state = session.xeapi.as_ref().expect("xeapi state installed");
    assert_eq!(state.server_key.public_key, [7; 32]);
    assert_eq!(state.server_key.version, "9.5.61");

    let captured = log.lock().unwrap();
    assert_eq!(captured[0].method, "POST");
    assert_eq!(captured[0].uri, "http://127.0.0.1:9/api/bsr/sk/get");
    assert_eq!(captured[0].headers["cookie"], "deviceId=DEV");
    let body = String::from_utf8_lossy(&captured[0].body);
    assert!(body.contains("timestamp=1700000000000"), "{body}");
    assert!(body.contains("nonce=0000000000000000"), "{body}");
    assert!(body.contains("requestType=active"), "{body}");
}

#[tokio::test]
async fn raw_redirect_captures_location() {
    let transport = MockTransport::new(|_| {
        let mut response = Response::new(Bytes::new());
        *response.status_mut() = StatusCode::FOUND;
        response.headers_mut().insert(
            http::header::LOCATION,
            HeaderValue::from_static("http://cdn.example/a.mp3"),
        );
        response
    });
    let client = client(transport);
    let mut session = session();

    let decoded = client
        .raw("/api/redirect/endpoint")
        .decode(DecodeKind::Redirect)
        .execute_raw(&mut session)
        .await
        .unwrap();

    assert_eq!(
        decoded.location.as_deref(),
        Some("http://cdn.example/a.mp3")
    );
    assert!(decoded.json.is_none());
}

#[tokio::test]
async fn nmtid_is_learned_from_set_cookie() {
    let transport = MockTransport::new(|_| {
        let mut response = Response::new(Bytes::from(r#"{"code":200,"data":{}}"#));
        response.headers_mut().append(
            http::header::SET_COOKIE,
            HeaderValue::from_static("NMTID=abc123; Path=/"),
        );
        response
    });
    let client = client(transport);
    let mut session = session();

    let _: ApiResponse<serde_json::Value> = client
        .handle()
        .execute(
            &mut session,
            spec("/api/learn/nmtid", EnvelopeId::Eapi, &[]),
        )
        .await
        .unwrap();

    assert_eq!(session.nmtid.as_deref(), Some("abc123"));
}

#[tokio::test]
async fn nmtid_placeholder_is_set_when_missing() {
    let client = client(MockTransport::json(r#"{"code":200,"data":{}}"#));
    let mut session = session();

    let _: ApiResponse<serde_json::Value> = client
        .handle()
        .execute(&mut session, spec("/api/no/nmtid", EnvelopeId::Eapi, &[]))
        .await
        .unwrap();

    let nmtid = session.nmtid.clone().unwrap();
    assert!(nmtid.starts_with("00O"), "{nmtid}");
    assert_eq!(nmtid.len(), 22);
}

#[tokio::test]
async fn eapi_retries_idempotent_call_after_learning_nmtid() {
    let calls = Arc::new(Mutex::new(0usize));
    let counter = calls.clone();
    let transport = MockTransport::new(move |_| {
        let mut count = counter.lock().unwrap();
        *count += 1;
        let first = *count == 1;
        let mut response = Response::new(Bytes::from(if first {
            r#"{"code":400,"msg":"need nmtid"}"#
        } else {
            r#"{"code":200,"data":{"ok":true}}"#
        }));
        if first {
            response.headers_mut().append(
                http::header::SET_COOKIE,
                HeaderValue::from_static("NMTID=abc123; Path=/"),
            );
        }
        response
    });
    let client = client(transport);
    let mut session = session();

    let response: ApiResponse<serde_json::Value> = client
        .handle()
        .execute(&mut session, spec("/api/retry", EnvelopeId::Eapi, &[]))
        .await
        .unwrap();

    assert_eq!(response.code, 200);
    assert_eq!(*calls.lock().unwrap(), 2);
}

#[tokio::test]
async fn eapi_does_not_retry_non_idempotent_call() {
    let calls = Arc::new(Mutex::new(0usize));
    let counter = calls.clone();
    let transport = MockTransport::new(move |_| {
        let mut count = counter.lock().unwrap();
        *count += 1;
        let mut response = Response::new(Bytes::from(r#"{"code":400,"msg":"need nmtid"}"#));
        response.headers_mut().append(
            http::header::SET_COOKIE,
            HeaderValue::from_static("NMTID=abc123; Path=/"),
        );
        response
    });
    let client = client(transport);
    let mut session = session();

    let mut call = spec("/api/write", EnvelopeId::Eapi, &[]);
    call.idempotent = false;
    let response: ApiResponse<serde_json::Value> =
        client.handle().execute(&mut session, call).await.unwrap();

    assert_eq!(response.code, 400);
    assert_eq!(*calls.lock().unwrap(), 1);
}

#[test]
fn session_round_trips_through_json() {
    let mut session = Session::new("DEV");
    session.set_cookie("MUSIC_U", "token");
    session.csrf = Some("csrf".into());
    session.nmtid = Some("nmtid".into());
    session.set_xeapi(XeapiServerKey {
        public_key: [7u8; 32],
        version: "9.5.61".into(),
        sk: "sk".into(),
    });

    let restored = Session::from_json(&session.to_json().unwrap()).unwrap();

    assert_eq!(restored.device_id, "DEV");
    assert_eq!(
        restored.cookies.get("MUSIC_U").map(String::as_str),
        Some("token")
    );
    assert_eq!(restored.csrf.as_deref(), Some("csrf"));
    assert_eq!(restored.nmtid.as_deref(), Some("nmtid"));
    assert_eq!(restored.xeapi.unwrap().server_key.version, "9.5.61");
}

#[tokio::test]
async fn tolerates_duplicated_json_objects() {
    let transport = MockTransport::new(|_| {
        Response::new(Bytes::from(
            r#"{"code":400,"msg":"参数错误"}{"code":400,"msg":"参数错误"}"#,
        ))
    });
    let client = client(transport);
    let mut session = session();

    let decoded = client
        .raw("/api/duplicated")
        .execute_raw(&mut session)
        .await
        .unwrap();

    assert_eq!(decoded.json.unwrap()["code"], 400);
}

#[tokio::test]
async fn raw_post_retry_is_opt_in() {
    for (idempotent, expected) in [(false, 1), (true, 2)] {
        let attempts = Arc::new(Mutex::new(0));
        let calls = Arc::clone(&attempts);
        let transport = MockTransport::new(move |request| {
            assert_eq!(request.method(), http::Method::POST);
            let mut calls = calls.lock().unwrap();
            *calls += 1;
            if *calls == 1 {
                Response::builder()
                    .header(http::header::SET_COOKIE, "NMTID=ready; Path=/")
                    .body(Bytes::from_static(br#"{"code":403}"#))
                    .unwrap()
            } else {
                Response::new(Bytes::from_static(br#"{"code":200}"#))
            }
        });
        let client = client(transport);
        let mut session = session();
        let mut call = client.raw("/api/example");
        if idempotent {
            call = call.idempotent(true);
        }
        call.execute_raw(&mut session).await.unwrap();
        assert_eq!(*attempts.lock().unwrap(), expected);
    }
}

#[tokio::test]
async fn eapi_retries_after_x_nmtid_replaces_placeholder() {
    let attempts = Arc::new(Mutex::new(0));
    let calls = Arc::clone(&attempts);
    let transport = MockTransport::new(move |request| {
        let mut calls = calls.lock().unwrap();
        *calls += 1;
        if *calls == 1 {
            assert!(
                request.headers()["cookie"]
                    .to_str()
                    .unwrap()
                    .contains("NMTID=00O")
            );
            Response::builder()
                .header("x-nmtid", "from-server")
                .body(Bytes::from_static(br#"{"code":403}"#))
                .unwrap()
        } else {
            let cookie = request.headers()["cookie"].to_str().unwrap();
            assert_eq!(cookie.matches("NMTID=").count(), 1);
            assert!(cookie.contains("NMTID=from-server"));
            Response::new(Bytes::from_static(br#"{"code":200}"#))
        }
    });
    let client = client(transport);
    let mut session = session();
    session.ensure_nmtid_placeholder(&ZeroRng);
    let response = client
        .raw("/api/example")
        .idempotent(true)
        .execute_raw(&mut session)
        .await
        .unwrap();
    assert_eq!(response.json.unwrap()["code"], 200);
    assert_eq!(*attempts.lock().unwrap(), 2);
}

type Reply = oneshot::Sender<Response<Bytes>>;
type PendingRequests = mpsc::UnboundedReceiver<(String, Reply)>;

struct GatedTransport(mpsc::UnboundedSender<(String, Reply)>);

impl Transport for GatedTransport {
    fn execute<'a>(
        &'a self,
        request: http::Request<Bytes>,
    ) -> BoxFuture<'a, Result<Response<Bytes>, TransportError>> {
        let (reply, response) = oneshot::channel();
        self.0
            .send((request.uri().path().to_owned(), reply))
            .expect("unexpected extra HTTP request");
        Box::pin(async move { Ok(response.await.expect("missing test response")) })
    }
}

fn gated_client() -> (Client, PendingRequests) {
    let (transport, requests) = mpsc::unbounded_channel();
    (client(GatedTransport(transport)), requests)
}

fn poll_pending<F: Future>(future: Pin<&mut F>) {
    assert!(
        future
            .poll(&mut Context::from_waker(Waker::noop()))
            .is_pending()
    );
}

fn start_request<F: Future>(
    future: Pin<&mut F>,
    requests: &mut PendingRequests,
    expected_path: &str,
) -> Reply {
    poll_pending(future);
    let (path, reply) = requests.try_recv().expect("HTTP request must be in flight");
    assert_eq!(path, expected_path);
    reply
}

#[tokio::test]
async fn concurrent_responses_merge_cookies_and_keep_the_server_nmtid() {
    let (client, mut requests) = gated_client();
    let handle = client.handle();
    let store = SessionStore::new(session());
    let mut first = pin!(handle.send_store(&store, spec("/api/one", EnvelopeId::Eapi, &[])));
    let mut second = pin!(handle.send_store(&store, spec("/api/two", EnvelopeId::Eapi, &[])));
    let reply_one = start_request(first.as_mut(), &mut requests, "/eapi/one");
    let reply_two = start_request(second.as_mut(), &mut requests, "/eapi/two");
    requests.close();

    reply_two
        .send(
            Response::builder()
                .header(http::header::SET_COOKIE, "TWO=2")
                .header("x-nmtid", "from-server")
                .body(Bytes::from_static(br#"{"code":200}"#))
                .unwrap(),
        )
        .unwrap();
    second.await.unwrap();
    reply_one
        .send(
            Response::builder()
                .header(http::header::SET_COOKIE, "ONE=1")
                .body(Bytes::from_static(br#"{"code":200}"#))
                .unwrap(),
        )
        .unwrap();
    first.await.unwrap();

    let state = store.snapshot().state;
    assert_eq!(state.cookies["ONE"], "1");
    assert_eq!(state.cookies["TWO"], "2");
    assert_eq!(state.nmtid.as_deref(), Some("from-server"));
}

#[tokio::test]
async fn replacing_the_session_discards_response_state_and_stops_retries() {
    let (client, mut requests) = gated_client();
    let handle = client.handle();
    let store = SessionStore::new(session());
    let mut call = pin!(handle.send_store(&store, spec("/api/one", EnvelopeId::Eapi, &[])));
    let reply = start_request(call.as_mut(), &mut requests, "/eapi/one");
    requests.close();
    store.replace(store.snapshot().state);
    reply
        .send(
            Response::builder()
                .header(http::header::SET_COOKIE, "MUSIC_U=old")
                .header("x-nmtid", "from-old-session")
                .body(Bytes::from_static(br#"{"code":403}"#))
                .unwrap(),
        )
        .unwrap();

    assert!(matches!(call.await, Err(Error::SessionChanged)));
    let state = store.snapshot().state;
    assert!(state.cookies.is_empty());
    assert!(state.nmtid.is_none());
}

#[tokio::test]
async fn a_new_identity_in_the_same_store_discards_an_older_response() {
    let (client, mut requests) = gated_client();
    let handle = client.handle();
    let store = SessionStore::new(session());
    let epoch = store.epoch();
    let mut call = pin!(handle.send_store(&store, spec("/api/one", EnvelopeId::Eapi, &[])));
    let reply = start_request(call.as_mut(), &mut requests, "/eapi/one");
    requests.close();
    store
        .update(epoch, |s| s.set_cookie("MUSIC_U", "new-account"))
        .unwrap();
    reply
        .send(
            Response::builder()
                .header(http::header::SET_COOKIE, "MUSIC_U=old-account")
                .body(Bytes::from_static(br#"{"code":200}"#))
                .unwrap(),
        )
        .unwrap();
    assert!(matches!(call.await, Err(Error::SessionChanged)));
    let snapshot = store.snapshot();
    assert_eq!(snapshot.epoch, epoch);
    assert_eq!(snapshot.state.cookies["MUSIC_U"], "new-account");
}

#[tokio::test]
async fn concurrent_first_xeapi_calls_share_the_handshake() {
    let (client, mut requests) = gated_client();
    let store = SessionStore::new(session());
    let mut first = pin!(client.ensure_xeapi_store(&store));
    let mut second = pin!(client.ensure_xeapi_store(&store));
    let reply = start_request(first.as_mut(), &mut requests, "/api/bsr/sk/get");
    poll_pending(second.as_mut());
    assert!(matches!(
        requests.try_recv(),
        Err(mpsc::error::TryRecvError::Empty)
    ));
    requests.close();
    reply.send(Response::new(handshake_body())).unwrap();
    first.await.unwrap();
    second.await.unwrap();
    assert_eq!(
        store.snapshot().state.xeapi.unwrap().server_key.public_key,
        [7; 32]
    );
}

#[tokio::test]
async fn pending_handshake_preserves_a_key_installed_in_the_store() {
    for body in [handshake_body(), Bytes::from_static(b"{}")] {
        let (client, mut requests) = gated_client();
        let store = SessionStore::new(session());
        let mut call = pin!(client.ensure_xeapi_store(&store));
        let reply = start_request(call.as_mut(), &mut requests, "/api/bsr/sk/get");
        requests.close();
        let key = XeapiServerKey {
            public_key: [5; 32],
            version: "configured".into(),
            sk: "configured".into(),
        };
        store
            .update(store.epoch(), |state| state.set_xeapi(key.clone()))
            .unwrap();
        reply.send(Response::new(body)).unwrap();
        call.await.unwrap();
        assert_eq!(store.snapshot().state.xeapi.unwrap().server_key, key);
    }
}

#[tokio::test]
async fn replacing_the_session_during_handshake_stops_the_business_request() {
    let (client, mut requests) = gated_client();
    let handle = client.handle();
    let store = SessionStore::new(session());
    let mut call = pin!(handle.send_store(&store, spec("/api/one", EnvelopeId::Xeapi, &[])));
    let reply = start_request(call.as_mut(), &mut requests, "/api/bsr/sk/get");
    requests.close();
    store.replace(Session::new("replacement"));
    reply.send(Response::new(handshake_body())).unwrap();
    assert!(matches!(call.await, Err(Error::SessionChanged)));
    assert!(store.snapshot().state.xeapi.is_none());
}

#[tokio::test]
async fn decode_error_preserves_set_cookie_for_both_session_modes() {
    let transport = MockTransport::new(|_| {
        Response::builder()
            .header(http::header::SET_COOKIE, "MUSIC_U=; Max-Age=0")
            .body(Bytes::from_static(b"{"))
            .unwrap()
    });
    let handle = client(transport).handle();
    let mut session = session();
    session.set_cookie("MUSIC_U", "original");
    let store = SessionStore::new(session.clone());
    let call = spec("/api/example", EnvelopeId::Plain, &[]);
    assert!(matches!(
        handle.send(&mut session, call.clone()).await,
        Err(Error::Decode(_))
    ));
    assert!(matches!(
        handle.send_store(&store, call).await,
        Err(Error::Decode(_))
    ));
    assert!(!session.has_identity());
    assert!(!store.snapshot().state.has_identity());
}

#[tokio::test]
async fn concurrent_xeapi_responses_merge_rotations_of_different_fields() {
    let (client, mut requests) = gated_client();
    let handle = client.handle();
    let mut session = session();
    session.set_xeapi(XeapiServerKey {
        public_key: [7; 32],
        version: "9.5.61".into(),
        sk: "sk".into(),
    });
    let store = SessionStore::new(session);
    let mut first = pin!(handle.send_store(&store, spec("/api/one", EnvelopeId::Xeapi, &[])));
    let mut second = pin!(handle.send_store(&store, spec("/api/two", EnvelopeId::Xeapi, &[])));
    let reply_one = start_request(first.as_mut(), &mut requests, "/xeapi/one");
    let reply_two = start_request(second.as_mut(), &mut requests, "/xeapi/two");
    requests.close();

    let body = Bytes::from(aes128_ecb_encrypt(EAPI_KEY, br#"{"code":200}"#).unwrap());
    reply_two
        .send(
            Response::builder()
                .header("x-encr-ssid", "rotated-id")
                .body(body.clone())
                .unwrap(),
        )
        .unwrap();
    second.await.unwrap();
    reply_one
        .send(
            Response::builder()
                .header("x-encr-sskey", hex::encode([8; 16]))
                .body(body)
                .unwrap(),
        )
        .unwrap();
    first.await.unwrap();
    let state = store.snapshot().state.xeapi.unwrap();
    assert_eq!(state.session_id.as_deref(), Some("rotated-id"));
    assert_eq!(state.session_key, Some([8; 16]));
}

#[tokio::test]
async fn nmtid_retry_requires_the_original_identity_in_both_session_modes() {
    let attempts = Arc::new(AtomicUsize::new(0));
    let calls = attempts.clone();
    let transport = MockTransport::new(move |request| {
        calls.fetch_add(1, Ordering::Relaxed);
        assert!(
            request.headers()["cookie"]
                .to_str()
                .unwrap()
                .contains("MUSIC_U=original")
        );
        Response::builder()
            .header(http::header::SET_COOKIE, "MUSIC_U=changed")
            .header("x-nmtid", "from-server")
            .body(Bytes::from_static(br#"{"code":403}"#))
            .unwrap()
    });
    let handle = client(transport).handle();
    let mut session = session();
    session.set_cookie("MUSIC_U", "original");
    let store = SessionStore::new(session.clone());
    let call = spec("/api/example", EnvelopeId::Eapi, &[]);
    let serial = handle.send(&mut session, call.clone()).await.unwrap();
    assert_eq!(attempts.load(Ordering::Relaxed), 1);
    let shared = handle.send_store(&store, call).await.unwrap();
    assert_eq!(attempts.load(Ordering::Relaxed), 2);
    for response in [serial, shared] {
        assert_eq!(response.json.unwrap()["code"], 403);
    }
    assert_eq!(session.cookies["MUSIC_U"], "changed");
    assert_eq!(store.snapshot().state.cookies["MUSIC_U"], "changed");
}

#[tokio::test]
async fn identity_expiring_before_the_retry_prevents_a_second_send() {
    struct TickingClock(AtomicU64);
    impl Clock for TickingClock {
        fn now_ms(&self) -> u64 {
            self.0.fetch_add(1, Ordering::Relaxed)
        }
    }

    let attempts = Arc::new(AtomicUsize::new(0));
    let calls = attempts.clone();
    let transport = MockTransport::new(move |request| {
        calls.fetch_add(1, Ordering::Relaxed);
        assert!(
            request.headers()["cookie"]
                .to_str()
                .unwrap()
                .contains("MUSIC_U=original")
        );
        Response::builder()
            .header("x-nmtid", "from-server")
            .body(Bytes::from_static(br#"{"code":403}"#))
            .unwrap()
    });
    let client = Client::builder()
        .transport(transport)
        .clock(TickingClock(AtomicU64::new(1_000)))
        .build();
    let session = Session::from_json(
        r#"{"device_id":"device","cookies":{"MUSIC_U":"original"},"cookie_expires_at":{"MUSIC_U":1002}}"#,
    ).unwrap();
    let store = SessionStore::new(session);
    let result = client
        .handle()
        .send_store(&store, spec("/api/example", EnvelopeId::Eapi, &[]))
        .await;
    assert!(matches!(result, Err(Error::SessionChanged)));
    assert_eq!(attempts.load(Ordering::Relaxed), 1);
}

#[tokio::test]
async fn credentials_expiring_after_a_flow_step_is_prepared_prevent_dispatch() {
    let transport = MockTransport::new(|_| panic!("expired credentials reached the transport"));
    let client = Client::builder()
        .transport(transport)
        .clock(FixedClock(1_002))
        .build();
    let mut state = Session::from_json(
        r#"{"device_id":"device","cookies":{"MUSIC_U":"account"},"cookie_expires_at":{"MUSIC_U":1002}}"#,
    ).unwrap();
    let mut origin = ncm_core::RequestSession::from(&mut state);
    let step = origin.next(1_000, 1_001).unwrap();
    let result = client
        .handle()
        .send_with_session(
            step,
            |_| {
                Ok(std::ops::ControlFlow::Continue(spec(
                    "/api/example",
                    EnvelopeId::Eapi,
                    &[],
                )))
            },
            |_, _, _| Ok(()),
        )
        .await;
    assert!(matches!(result, Err(Error::SessionChanged)));
}
