use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use bytes::Bytes;
use http::{Request, Response, header};
use ncm_api::Client;
use ncm_core::{Clock, Error, MockTransport, RequestSession, Session, SessionStore};
use ncm_flows::playback::{ScrobbleCause, ScrobbleError, scrobble};
use serde_json::{Value, json};

const FIXTURES: &str = include_str!("../../ncm-api/tests/fixtures/api_enhanced.json");

fn session_target<'a>(
    shared: bool,
    session: &'a mut Session,
    store: &'a SessionStore,
) -> RequestSession<'a> {
    if shared { store.into() } else { session.into() }
}

fn assert_session_change(error: ScrobbleError, accepted: Value) {
    assert_eq!(error.stage, "play");
    assert_eq!(error.first_response.as_deref(), Some(&accepted));
    assert!(error.first_file_name.is_none());
    assert!(error.response.is_none());
    assert!(matches!(
        error.source,
        ScrobbleCause::Request(Error::SessionChanged)
    ));
}

fn check_request(request: &Request<Bytes>, expected: &Value) {
    let logical_path = expected["path"].as_str().unwrap();
    assert_eq!(request.method(), http::Method::POST);
    assert_eq!(
        request.uri().to_string(),
        format!(
            "{}/{}/{}",
            expected["domain"].as_str().unwrap(),
            expected["envelope"].as_str().unwrap(),
            logical_path.strip_prefix("/api/").unwrap()
        )
    );
    assert_eq!(expected["antiCheat"], "none");
    assert!(!request.headers().contains_key("X-antiCheatToken"));

    let form = std::str::from_utf8(request.body()).unwrap();
    let encrypted = form.strip_prefix("params=").unwrap();
    let bytes = ncm_crypto::eapi_decrypt(encrypted).unwrap();
    let mut fields = std::str::from_utf8(&bytes)
        .unwrap()
        .split(ncm_crypto::EAPI_SEP);
    assert_eq!(fields.next(), Some(logical_path));
    let mut params: Value = serde_json::from_str(fields.next().unwrap()).unwrap();
    let inner = params.as_object_mut().unwrap().remove("header").unwrap();
    // The upstream puts its JSON string (including field order and string IDs) inside eapi.
    assert_eq!(params, expected["params"]);
    let cookie = request.headers()[header::COOKIE].to_str().unwrap();
    let cookies: std::collections::BTreeMap<_, _> = cookie
        .split("; ")
        .map(|entry| entry.split_once('=').unwrap())
        .collect();
    let os = expected["cookie"]["os"]
        .as_str()
        .or_else(|| {
            expected["cookie"]
                .as_str()
                .and_then(|cookie| cookie.strip_prefix("os="))
        })
        .unwrap();
    assert_eq!(cookies.get("os").copied(), Some(os));
    assert_eq!(inner["os"], os);
    let account = expected["cookie"].get("MUSIC_U").and_then(Value::as_str);
    assert_eq!(cookies.get("MUSIC_U").copied(), account);
    assert_eq!(inner["MUSIC_U"].as_str(), account);
    if os == "osx" {
        assert!(
            request.headers()[header::USER_AGENT]
                .to_str()
                .unwrap()
                .contains("Macintosh")
        );
    }
}

#[tokio::test]
async fn classic_scrobble_matches_recorded_requests_and_partial_results() {
    let fixtures: Value = serde_json::from_str(FIXTURES).unwrap();
    for name in [
        "scrobble",
        "scrobble.no_time",
        "scrobble.rejected",
        "scrobble.unauthenticated",
    ] {
        let case = &fixtures["cases"][name];
        for shared in [false, true] {
            let requests = case["requests"].as_array().unwrap().clone();
            let replies = case["replies"].as_array().unwrap().clone();
            let calls = Arc::new(AtomicUsize::new(0));
            let count = calls.clone();
            let transport = MockTransport::new(move |request| {
                let index = count.fetch_add(1, Ordering::Relaxed);
                check_request(request, &requests[index]);
                let reply = &replies[index];
                Response::builder()
                    .status(u16::try_from(reply["status"].as_u64().unwrap()).unwrap())
                    .body(Bytes::from(reply["body"].to_string()))
                    .unwrap()
            });
            let client =
                Client::from_core(ncm_core::Client::builder().transport(transport).build());
            let mut session = Session::new("fixture-device");
            let query = &case["query"];
            if let Some(cookies) = query["cookie"].as_object() {
                for (name, value) in cookies {
                    session.set_cookie(name, value.as_str().unwrap());
                }
            }
            let store = SessionStore::new(session.clone());
            let target = session_target(shared, &mut session, &store);
            let result = scrobble(
                &client,
                target,
                query["id"].as_str().unwrap(),
                query["sourceid"].as_str().unwrap(),
                query["time"].as_str(),
            )
            .await;
            let count = calls.load(Ordering::Relaxed);
            assert_eq!(count, case["requests"].as_array().unwrap().len(), "{name}");
            if let Some(rejected) = case.get("rejected") {
                let error = result.unwrap_err();
                assert_eq!(error.response.as_deref(), Some(&rejected["body"]));
                assert_eq!(error.stage, if count == 1 { "startplay" } else { "play" });
                let first = if count == 1 {
                    None
                } else {
                    Some(&case["replies"][0]["body"])
                };
                assert_eq!(error.first_response.as_deref(), first);
                assert!(error.first_file_name.is_none());
                assert!(
                    matches!(error.source, ScrobbleCause::Http(status) if u64::from(status) == rejected["status"].as_u64().unwrap())
                );
            } else {
                let receipt = result.unwrap();
                let details = &case["returned"]["body"]["details"];
                assert_eq!(receipt.startplay, details["startplay"]);
                assert_eq!(receipt.play, details["play"]);
            }
        }
    }
}

#[tokio::test]
async fn accepted_startplay_never_continues_under_a_replacement_account_or_device() {
    for (key, replacement) in [
        ("MUSIC_U", "MUSIC_U=new-account; Path=/"),
        ("deviceId", "deviceId=new-device; Path=/"),
    ] {
        for shared in [false, true] {
            let calls = Arc::new(AtomicUsize::new(0));
            let count = calls.clone();
            let transport = MockTransport::new(move |_| {
                assert_eq!(count.fetch_add(1, Ordering::Relaxed), 0);
                Response::builder()
                    .header(header::SET_COOKIE, replacement)
                    .body(Bytes::from_static(br#"{"code":200,"accepted":"first"}"#))
                    .unwrap()
            });
            let client =
                Client::from_core(ncm_core::Client::builder().transport(transport).build());
            let mut session = Session::new("fixture-device");
            session.set_cookie(key, "original");
            let store = SessionStore::new(session.clone());
            let target = session_target(shared, &mut session, &store);
            let error = scrobble(&client, target, "9", "37", Some("12.5"))
                .await
                .unwrap_err();
            assert_session_change(error, json!({"code":200,"accepted":"first"}));
            assert_eq!(calls.load(Ordering::Relaxed), 1);
        }
    }
}

struct DeviceExpiry {
    replied: Arc<AtomicBool>,
    ticks_after_reply: AtomicUsize,
    valid_ticks: usize,
}

impl Clock for DeviceExpiry {
    fn now_ms(&self) -> u64 {
        if self.replied.load(Ordering::Relaxed)
            && self.ticks_after_reply.fetch_add(1, Ordering::Relaxed) >= self.valid_ticks
        {
            2_000
        } else {
            1_000
        }
    }
}

#[tokio::test]
async fn device_cookie_expiry_before_play_preparation_or_sealing_stops_the_second_write() {
    for shared in [false, true] {
        // One tick records receipt, two ticks also allow preparation before the device expires.
        for valid_ticks in [1, 2] {
            let replied = Arc::new(AtomicBool::new(false));
            let clock = DeviceExpiry {
                replied: replied.clone(),
                ticks_after_reply: AtomicUsize::new(0),
                valid_ticks,
            };
            let calls = Arc::new(AtomicUsize::new(0));
            let count = calls.clone();
            let transport = MockTransport::new(move |request| {
                assert_eq!(count.fetch_add(1, Ordering::Relaxed), 0);
                assert!(
                    request.headers()[header::COOKIE]
                        .to_str()
                        .unwrap()
                        .split("; ")
                        .any(|entry| entry == "deviceId=imported")
                );
                replied.store(true, Ordering::Relaxed);
                Response::new(Bytes::from_static(br#"{"code":200}"#))
            });
            let client = Client::from_core(
                ncm_core::Client::builder()
                    .clock(clock)
                    .transport(transport)
                    .build(),
            );
            let mut session = Session::from_json(r#"{"device_id":"fallback","cookies":{"MUSIC_U":"fixture-user","deviceId":"imported"},"cookie_expires_at":{"deviceId":2000}}"#).unwrap();
            let store = SessionStore::new(session.clone());
            let target = session_target(shared, &mut session, &store);
            let error = scrobble(&client, target, "9", "37", Some("8"))
                .await
                .unwrap_err();
            assert_session_change(error, json!({"code":200}));
            assert_eq!(calls.load(Ordering::Relaxed), 1);
        }
    }
}

#[tokio::test]
async fn rejected_business_write_retains_json_and_never_retries_after_nmtid() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let transport = MockTransport::new(move |_| {
        assert_eq!(count.fetch_add(1, Ordering::Relaxed), 0);
        Response::builder()
            .header(header::SET_COOKIE, "NMTID=fresh; Path=/")
            .body(Bytes::from_static(br#"{"code":403,"msg":"rejected"}"#))
            .unwrap()
    });
    let client = Client::from_core(ncm_core::Client::builder().transport(transport).build());
    let mut session = Session::new("fixture-device");
    let error = scrobble(&client, &mut session, "9", "37", None)
        .await
        .unwrap_err();
    assert_eq!(error.stage, "startplay");
    assert!(error.first_response.is_none());
    assert_eq!(
        error.response.as_deref(),
        Some(&json!({"code":403,"msg":"rejected"}))
    );
    assert!(matches!(
        error.source,
        ScrobbleCause::Request(Error::Api { code: 403, .. })
    ));
    assert_eq!(calls.load(Ordering::Relaxed), 1);
}

struct ReplaceAfterStart {
    store: SessionStore,
    replacement: Session,
    ticks: Arc<AtomicUsize>,
}

impl Clock for ReplaceAfterStart {
    fn now_ms(&self) -> u64 {
        // The first tick timestamps the reply. The next prepares the second
        // request after the start response has been committed.
        if self.ticks.load(Ordering::Relaxed) != 0
            && self.ticks.fetch_add(1, Ordering::Relaxed) == 2
        {
            self.store.replace(self.replacement.clone());
        }
        1_000
    }
}

#[tokio::test]
async fn a_same_identity_store_replacement_between_events_stops_play() {
    let session = Session::new("fixture-device");
    let store = SessionStore::new(session.clone());
    let ticks = Arc::new(AtomicUsize::new(0));
    let clock = ReplaceAfterStart {
        store: store.clone(),
        replacement: session,
        ticks: ticks.clone(),
    };
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let transport = MockTransport::new(move |_| {
        assert_eq!(count.fetch_add(1, Ordering::Relaxed), 0);
        ticks.store(1, Ordering::Relaxed);
        Response::new(Bytes::from_static(br#"{"code":200}"#))
    });
    let client = Client::from_core(
        ncm_core::Client::builder()
            .clock(clock)
            .transport(transport)
            .build(),
    );
    let epoch = store.epoch();
    let error = scrobble(&client, &store, "9", "37", Some("8"))
        .await
        .unwrap_err();
    assert_ne!(store.epoch(), epoch);
    assert_session_change(error, json!({"code":200}));
    assert_eq!(calls.load(Ordering::Relaxed), 1);
}
