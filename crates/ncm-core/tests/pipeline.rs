use std::sync::{Arc, Mutex};

use bytes::Bytes;
use http::{HeaderMap, HeaderValue, Response, StatusCode};
use ncm_core::{
    AntiCheat, ApiResponse, BoxFuture, CallSpec, Client, Clock, DecodeKind, EnvelopeId,
    EnvelopeRef, Error, MockTransport, Platform, Rng, Session, Transport, TransportError,
};
use ncm_crypto::{EAPI_KEY, XeapiServerKey, aes128_ecb_encrypt, eapi_decrypt};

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
        params: params
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect(),
        headers: HeaderMap::new(),
        decode: DecodeKind::Json,
        anti_cheat: AntiCheat::None,
        idempotent: true,
    }
}

fn client(transport: MockTransport) -> Client {
    Client::builder()
        .base_url("http://127.0.0.1:9")
        .transport(transport)
        .device_id("0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123")
        .clock(FixedClock(1_700_000_000_000))
        .rng(ZeroRng)
        .build()
}

#[tokio::test]
async fn eapi_pipeline_seals_headers_and_decodes() {
    let (log, transport) = capture();
    let client = client(transport);

    let response: ApiResponse<serde_json::Value> = client
        .handle()
        .execute(spec(
            "/api/song/enhance/player/url/v1",
            EnvelopeId::Eapi,
            &[("ids", "[33894312]"), ("level", "exhigh")],
        ))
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

    let body = std::str::from_utf8(&req.body).unwrap();
    let params = body.strip_prefix("params=").expect("params body");
    let plain = eapi_decrypt(params).unwrap();
    let plain = String::from_utf8(plain).unwrap();
    let payload = plain
        .split("-36cd479b6b5-")
        .nth(1)
        .expect("eapi plaintext has uri/body/digest segments");
    let json: serde_json::Value = serde_json::from_str(payload).unwrap();

    assert_eq!(json["ids"], "[33894312]");
    assert_eq!(
        json["header"]["deviceId"],
        "0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123"
    );
    assert_eq!(json["header"]["os"], "pc");
    assert!(
        json["header"]["requestId"]
            .as_str()
            .unwrap()
            .starts_with("1700000000000_")
    );
}

#[tokio::test]
async fn envelope_override_rewrites_host_prefix_and_body() {
    let (log, transport) = capture();
    let client = client(transport);

    let mut call = spec(
        "/api/song/enhance/player/url",
        EnvelopeId::Eapi,
        &[("id", "1")],
    );
    call.envelope = Some(ncm_core::EnvelopeRef::Id(EnvelopeId::Weapi));

    let _: ApiResponse<serde_json::Value> = client.handle().execute(call).await.unwrap();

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
    let client = Client::builder()
        .default_platform(Platform::Android)
        .base_url("http://127.0.0.1:9")
        .transport(transport)
        .device_id("DEV")
        .clock(FixedClock(1_700_000_000_000))
        .rng(ZeroRng)
        .build();
    client.session().write().unwrap().set_xeapi(XeapiServerKey {
        public_key: [7u8; 32],
        version: "9.5.61".into(),
        sk: "sk".into(),
    });

    let response: ApiResponse<serde_json::Value> = client
        .handle()
        .execute(spec(
            "/api/song/enhance/player/url/v1",
            EnvelopeId::Xeapi,
            &[("ids", "[1]")],
        ))
        .await
        .unwrap();

    assert_eq!(response.payload().unwrap()["url"], "http://cdn/x.mp3");
}

#[tokio::test]
async fn xeapi_request_has_c_s_r_fields() {
    let (log, transport) = capture();
    let client = client(transport);
    client.session().write().unwrap().set_xeapi(XeapiServerKey {
        public_key: [7u8; 32],
        version: "9.5.61".into(),
        sk: "sk".into(),
    });

    // The capture transport returns plain JSON, so decoding the xeapi
    // response necessarily fails; the request has already been sent.
    let _ = client
        .handle()
        .execute::<serde_json::Value>(spec(
            "/api/song/enhance/player/url/v1",
            EnvelopeId::Xeapi,
            &[("ids", "[1]")],
        ))
        .await;

    let captured = log.lock().unwrap();
    let req = &captured[0];
    let body = std::str::from_utf8(&req.body).unwrap();
    assert!(body.contains("C="));
    assert!(body.contains("&S="));
    assert!(body.contains("&R="));
    assert_eq!(req.headers["X-Client-Enc-State"], "ENCRYPTED");
    assert_eq!(req.headers["x-aeapi"], "true");
    assert_eq!(
        req.headers["x-deviceid"],
        "0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123"
    );
}

#[tokio::test]
async fn raw_call_reuses_the_pipeline() {
    let (log, transport) = capture();
    let client = client(transport);

    let response: ApiResponse<serde_json::Value> = client
        .raw("/api/not/in/the/registry")
        .param("foo", "bar")
        .execute()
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
    let error = client
        .raw("https://evil.example/steal")
        .execute::<serde_json::Value>()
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
    let response: ApiResponse<serde_json::Value> = client
        .handle()
        .execute(spec("/api/user/account", EnvelopeId::Eapi, &[]))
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
    let _: ApiResponse<serde_json::Value> = client
        .handle()
        .execute(spec("/api/login", EnvelopeId::Eapi, &[]))
        .await
        .unwrap();
    assert_eq!(
        client
            .session()
            .read()
            .unwrap()
            .cookies
            .get("MUSIC_U")
            .map(String::as_str),
        Some("token123")
    );
}

#[tokio::test]
async fn xeapi_handshake_populates_session() {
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
    let body = serde_json::json!({
        "code": 200,
        "data": {
            "encryptedData": encrypted,
            "timestamp": timestamp,
            "signature": signature,
        }
    })
    .to_string();

    let log = Arc::new(Mutex::new(Vec::<Captured>::new()));
    let sink = log.clone();
    let transport = MockTransport::new(move |request| {
        sink.lock().unwrap().push(Captured {
            method: request.method().to_string(),
            uri: request.uri().to_string(),
            headers: request.headers().clone(),
            body: request.body().clone(),
        });
        Response::new(Bytes::from(body.clone()))
    });

    let client = Client::builder()
        .base_url("http://127.0.0.1:9")
        .transport(transport)
        .device_id("DEV")
        .clock(FixedClock(1_700_000_000_000))
        .rng(ZeroRng)
        .build();

    client.ensure_xeapi().await.unwrap();

    {
        let session = client.session().read().unwrap();
        let state = session.xeapi.as_ref().expect("xeapi state installed");
        assert_eq!(state.server_key.public_key, public);
        assert_eq!(state.server_key.version, "9.5.61");
    }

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

    let decoded = client
        .raw("/api/redirect/endpoint")
        .decode(DecodeKind::Redirect)
        .execute_raw()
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

    let _: ApiResponse<serde_json::Value> = client
        .handle()
        .execute(spec("/api/learn/nmtid", EnvelopeId::Eapi, &[]))
        .await
        .unwrap();

    assert_eq!(
        client.session().read().unwrap().nmtid.as_deref(),
        Some("abc123")
    );
}

#[tokio::test]
async fn nmtid_placeholder_is_set_when_missing() {
    let client = client(MockTransport::json(r#"{"code":200,"data":{}}"#));

    let _: ApiResponse<serde_json::Value> = client
        .handle()
        .execute(spec("/api/no/nmtid", EnvelopeId::Eapi, &[]))
        .await
        .unwrap();

    let nmtid = client.session().read().unwrap().nmtid.clone().unwrap();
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

    let response: ApiResponse<serde_json::Value> = client
        .handle()
        .execute(spec("/api/retry", EnvelopeId::Eapi, &[]))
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

    let mut call = spec("/api/write", EnvelopeId::Eapi, &[]);
    call.idempotent = false;
    let response: ApiResponse<serde_json::Value> = client.handle().execute(call).await.unwrap();

    assert_eq!(response.code, 400);
    assert_eq!(*calls.lock().unwrap(), 1);
}

#[test]
fn session_round_trips_through_json() {
    let mut session = ncm_core::Session::new("DEV");
    session.set_cookie("MUSIC_U", "token");
    session.csrf = Some("csrf".into());
    session.nmtid = Some("nmtid".into());
    session.set_xeapi(XeapiServerKey {
        public_key: [7u8; 32],
        version: "9.5.61".into(),
        sk: "sk".into(),
    });

    let restored = ncm_core::Session::from_json(&session.to_json().unwrap()).unwrap();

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

    let decoded = client.raw("/api/duplicated").execute_raw().await.unwrap();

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
        let mut call = client.raw("/api/example");
        if idempotent {
            call = call.idempotent(true);
        }
        call.execute_raw().await.unwrap();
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
    client
        .session()
        .write()
        .unwrap()
        .ensure_nmtid_placeholder(&ZeroRng);
    let response = client
        .raw("/api/example")
        .idempotent(true)
        .execute_raw()
        .await
        .unwrap();
    assert_eq!(response.json.unwrap()["code"], 200);
    assert_eq!(*attempts.lock().unwrap(), 2);
}

#[tokio::test]
async fn response_cannot_update_a_restored_session() {
    struct DelayedResponse {
        started: Arc<tokio::sync::Notify>,
        release: Arc<tokio::sync::Notify>,
    }

    impl Transport for DelayedResponse {
        fn execute<'a>(
            &'a self,
            _request: http::Request<Bytes>,
        ) -> BoxFuture<'a, Result<Response<Bytes>, TransportError>> {
            Box::pin(async move {
                self.started.notify_one();
                self.release.notified().await;
                Ok(Response::builder()
                    .header(
                        http::header::SET_COOKIE,
                        "MUSIC_U=previous-response; Path=/",
                    )
                    .body(Bytes::from_static(br#"{"code":200}"#))
                    .unwrap())
            })
        }
    }

    let started = Arc::new(tokio::sync::Notify::new());
    let release = Arc::new(tokio::sync::Notify::new());
    let client = Client::builder()
        .transport(DelayedResponse {
            started: Arc::clone(&started),
            release: Arc::clone(&release),
        })
        .build();
    client
        .session()
        .write()
        .unwrap()
        .set_cookie("MUSIC_U", "restored");
    let saved = client.session().read().unwrap().to_json().unwrap();

    let call = client.raw("/api/example").envelope(EnvelopeId::Plain);
    let in_flight = tokio::spawn(call.execute_raw());
    started.notified().await;
    *client.session().write().unwrap() = Session::from_json(&saved).unwrap();
    release.notify_one();

    assert!(matches!(
        in_flight.await.unwrap(),
        Err(Error::SessionChanged)
    ));
    assert_eq!(client.session().read().unwrap().music_u(), Some("restored"));
}
