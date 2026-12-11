use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};

use bytes::Bytes;
use http::{Request, Response};
use ncm_api::Client;
use ncm_core::{Clock, MockTransport, Rng, Session, SessionStore};
use ncm_flows::playback::{ScrobbleV1Args, scrobble_v1};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

static FIXTURES: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../ncm-api/tests/fixtures/api_enhanced.json"
    ))
    .unwrap()
});

struct FixedTime(u64);

impl Clock for FixedTime {
    fn now_ms(&self) -> u64 {
        self.0
    }
}

#[derive(Default)]
struct FixtureRng(AtomicU8);

impl Rng for FixtureRng {
    fn fill(&self, bytes: &mut [u8]) {
        let value = match bytes.len() {
            32 | 16 | 2 | 3 => 0x11,
            _ => self.0.fetch_add(1, Ordering::Relaxed) + 1,
        };
        bytes.fill(value);
    }
}

fn inputs(case: &Value) -> (Session, ScrobbleV1Args) {
    let query = &case["query"];
    let mut session = Session::new("local-device-id");
    for (k, v) in query["cookie"].as_object().unwrap() {
        session.set_cookie(k, v.as_str().unwrap());
    }
    let text = |key: &str| query[key].as_str().map(str::to_owned);
    let args = ScrobbleV1Args {
        song_id: query["id"].as_str().unwrap().parse().unwrap(),
        played_seconds: query["time"].as_str().unwrap().parse().unwrap(),
        total_seconds: text("total").map(|s| s.parse().unwrap()),
        source_id: text("sourceid"),
        source: text("source"),
        bitrate: text("bitrate").map(|s| s.parse().unwrap()),
        level: text("level"),
        plv_context: case["contexts"]["PLV"].as_object().cloned(),
        pld_context: case["contexts"]["PLD"].as_object().cloned(),
    };
    (session, args)
}

fn check_upload(req: &Request<Bytes>, upstream: &Value) -> String {
    assert_eq!(req.method().as_str(), upstream["method"]);
    assert_eq!(req.uri().to_string(), upstream["url"]);
    for header in [
        "Cookie",
        "Referer",
        "User-Agent",
        "Accept-Encoding",
        "Accept-Language",
    ] {
        assert_eq!(
            req.headers()[header].to_str().unwrap(),
            upstream["headers"][header],
            "{header}"
        );
    }
    let boundary = req.headers()["Content-Type"]
        .to_str()
        .unwrap()
        .strip_prefix("multipart/form-data; boundary=")
        .unwrap();
    let body = req.body().as_ref();
    let body = body
        .strip_prefix(format!("--{boundary}\r\n").as_bytes())
        .unwrap()
        .strip_suffix(format!("\r\n--{boundary}--\r\n").as_bytes())
        .unwrap();
    let header_end = body.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
    let file_name = std::str::from_utf8(&body[..header_end])
        .unwrap()
        .strip_prefix("Content-Disposition: form-data; name=\"file\"; filename=\"")
        .unwrap()
        .strip_suffix("\"\r\nContent-Type: multipart/form-data")
        .unwrap();
    let file_parts: Vec<_> = file_name.split('_').collect();
    assert_eq!(file_parts.len(), 4);
    assert_eq!(file_parts[0], "op");
    assert!((10_000..100_000).contains(&file_parts[1].parse::<u32>().unwrap()));
    assert_eq!(file_parts[2], "0");
    assert_ne!(file_parts[3].parse::<u32>().unwrap(), 0);

    let packet = &body[header_end + 4..];
    assert_eq!(packet.len() as u64, upstream["hostSize"]);
    assert_eq!(
        format!("{:x}", Sha256::digest(packet)),
        upstream["hostSha256"],
        "{}",
        upstream["stage"]
    );
    file_name.to_owned()
}

#[tokio::test]
async fn ncbl_replays_both_modules_uploads_and_checks_each_filename() {
    for name in [
        "scrobble_v1",
        "scrobble_v1.defaults",
        "scrobble_v1.plv_rejected",
        "scrobble_v1.pld_rejected",
    ] {
        let case = &FIXTURES["cases"][name];
        let (session, args) = inputs(case);
        let uploads = case["uploads"].as_array().unwrap();
        let count = Arc::new(AtomicUsize::new(0));
        let sent = count.clone();
        let transport = MockTransport::new(move |request| {
            let upload = &uploads[sent.fetch_add(1, Ordering::SeqCst)];
            let file_name = check_upload(request, upload);
            let mut reply = upload["response"].clone();
            if reply["data"]["successfiles"][0] == upload["fileName"] {
                reply["data"]["successfiles"] = json!([file_name]);
            }
            Response::new(Bytes::from(reply.to_string()))
        });
        let core = ncm_core::Client::builder()
            .transport(transport)
            .clock(FixedTime(case["timeMs"].as_u64().unwrap()))
            .rng(FixtureRng::default())
            .build();
        let client = Client::from_core(core);
        let store = SessionStore::new(session);
        let result = scrobble_v1(&client, &store, &args).await;
        if name.ends_with("rejected") {
            let error = result.unwrap_err();
            assert_eq!(error.stage, uploads.last().unwrap()["stage"]);
            assert_eq!(
                error.response.as_ref().unwrap()["data"]["successfiles"],
                json!(["another-file"])
            );
            assert_eq!(error.first_file_name.is_some(), error.stage == "PLD");
            assert_eq!(error.first_response.is_some(), error.stage == "PLD");
        } else {
            let receipt = result.unwrap();
            assert_ne!(receipt.plv.file_name, receipt.pld.file_name);
            for accepted in [receipt.plv, receipt.pld] {
                assert_eq!(
                    accepted.response["data"]["successfiles"][0],
                    accepted.file_name
                );
            }
        }
        assert_eq!(count.load(Ordering::SeqCst), uploads.len(), "{name}");
    }
}

#[tokio::test]
async fn invalid_duration_and_anonymous_identity_fail_before_upload() {
    for name in ["scrobble_v1.invalid", "scrobble_v1.no_auth"] {
        let case = &FIXTURES["cases"][name];
        let (mut session, args) = inputs(case);
        let transport = MockTransport::new(|_| panic!("invalid scrobble sent a request"));
        let core = ncm_core::Client::builder().transport(transport).build();
        let error = scrobble_v1(&Client::from_core(core), &mut session, &args)
            .await
            .unwrap_err();
        assert!(error.first_response.is_none());
        assert!(case["uploads"].as_array().unwrap().is_empty());
    }
}

#[tokio::test]
async fn an_identity_change_after_plv_keeps_its_receipt_and_stops_pld() {
    let case = &FIXTURES["cases"]["scrobble_v1"];
    let (session, args) = inputs(case);
    let count = Arc::new(AtomicUsize::new(0));
    let sent = count.clone();
    let transport = MockTransport::new(move |request| {
        assert_eq!(sent.fetch_add(1, Ordering::SeqCst), 0);
        let name = check_upload(request, &case["uploads"][0]);
        let reply = json!({"code": 200, "data": {"successfiles": [name]}});
        Response::builder()
            .header("Set-Cookie", "MUSIC_U=another-fixture-account")
            .body(Bytes::from(reply.to_string()))
            .unwrap()
    });
    let core = ncm_core::Client::builder()
        .transport(transport)
        .clock(FixedTime(case["timeMs"].as_u64().unwrap()))
        .rng(FixtureRng::default())
        .build();
    let store = SessionStore::new(session);
    let error = scrobble_v1(&Client::from_core(core), &store, &args)
        .await
        .unwrap_err();
    assert_eq!(error.stage, "PLD");
    assert_eq!(
        error.first_response.as_ref().unwrap()["data"]["successfiles"][0],
        error.first_file_name.unwrap()
    );
    assert!(matches!(
        error.source,
        ncm_flows::playback::ScrobbleCause::Request(ncm_core::Error::SessionChanged)
    ));
    assert_eq!(count.load(Ordering::SeqCst), 1);
}
