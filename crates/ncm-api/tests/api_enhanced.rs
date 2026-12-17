//! Compare generated calls with the arguments received by api-enhanced's request function.
//! Regenerate the committed captures with `node tests/record_api_enhanced.mjs <upstream-clone>`.

#![cfg(any(
    feature = "api-activate",
    feature = "api-album",
    feature = "api-artist",
    feature = "api-broadcast",
    feature = "api-captcha",
    feature = "api-cellphone",
    feature = "api-cloud",
    feature = "api-comment",
    feature = "api-countries",
    feature = "api-creator",
    feature = "api-device",
    feature = "api-dj",
    feature = "api-fanscenter",
    feature = "api-history",
    feature = "api-homepage",
    feature = "api-hot",
    feature = "api-listen",
    feature = "api-listentogether",
    feature = "api-lyric",
    feature = "api-mlog",
    feature = "api-msg",
    feature = "api-music",
    feature = "api-musician",
    feature = "api-mv",
    feature = "api-nickname",
    feature = "api-personal",
    feature = "api-personalized",
    feature = "api-playback",
    feature = "api-playlist",
    feature = "api-playmode",
    feature = "api-program",
    feature = "api-recent",
    feature = "api-recommend",
    feature = "api-record",
    feature = "api-register",
    feature = "api-search",
    feature = "api-sheet",
    feature = "api-simi",
    feature = "api-song",
    feature = "api-style",
    feature = "api-threshold",
    feature = "api-top",
    feature = "api-topic",
    feature = "api-toplist",
    feature = "api-ugc",
    feature = "api-user",
    feature = "api-video",
    feature = "api-vip",
    feature = "api-voice",
    feature = "api-voicelist",
    feature = "api-yunbei",
))]

use std::any::Any;
use std::collections::BTreeMap;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use bytes::Bytes;
#[cfg(feature = "api-song")]
use ncm_api::Level;
#[cfg(feature = "api-search")]
use ncm_api::SearchType;
use ncm_api::prelude::RequestBuilder;
use ncm_api::{Client, Platform};
#[cfg(feature = "api-user")]
use ncm_core::Error;
use ncm_core::{EnvelopeRef, MockTransport, Rng, Session};
use serde::Deserialize;
use serde_json::{Map, Value, json};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Fixtures {
    method: String,
    device_id: String,
    cases: BTreeMap<String, Case>,
}

#[derive(Deserialize)]
struct Case {
    query: Map<String, Value>,
    #[serde(rename = "deviceId")]
    device_id: Option<String>,
    request: Option<Capture>,
    reply: Option<Reply>,
    returned: Option<Value>,
    #[cfg(feature = "api-device")]
    rejected: Option<Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Capture {
    path: String,
    params: Map<String, Value>,
    envelope: String,
    anti_cheat: String,
    cookie: Value,
}

#[derive(Deserialize)]
struct Reply {
    status: u16,
    cookie: Vec<String>,
    body: Value,
}

static FIXTURES: LazyLock<Fixtures> =
    LazyLock::new(|| serde_json::from_str(include_str!("fixtures/api_enhanced.json")).unwrap());

impl Case {
    fn params(&self) -> &Map<String, Value> {
        &self.request.as_ref().unwrap().params
    }

    #[cfg(any(
        feature = "api-activate",
        feature = "api-album",
        feature = "api-artist",
        feature = "api-broadcast",
        feature = "api-captcha",
        feature = "api-cellphone",
        feature = "api-cloud",
        feature = "api-comment",
        feature = "api-countries",
        feature = "api-creator",
        feature = "api-device",
        feature = "api-dj",
        feature = "api-fanscenter",
        feature = "api-history",
        feature = "api-homepage",
        feature = "api-hot",
        feature = "api-listen",
        feature = "api-listentogether",
        feature = "api-lyric",
        feature = "api-mlog",
        feature = "api-msg",
        feature = "api-music",
        feature = "api-musician",
        feature = "api-mv",
        feature = "api-nickname",
        feature = "api-personal",
        feature = "api-personalized",
        feature = "api-playback",
        feature = "api-playlist",
        feature = "api-playmode",
        feature = "api-program",
        feature = "api-recent",
        feature = "api-recommend",
        feature = "api-record",
        feature = "api-register",
        feature = "api-search",
        feature = "api-sheet",
        feature = "api-simi",
        feature = "api-song",
        feature = "api-style",
        feature = "api-threshold",
        feature = "api-top",
        feature = "api-topic",
        feature = "api-toplist",
        feature = "api-ugc",
        feature = "api-user",
        feature = "api-video",
        feature = "api-vip",
        feature = "api-voice",
        feature = "api-voicelist",
        feature = "api-yunbei",
    ))]
    fn text(&self, key: &str) -> &str {
        self.query[key].as_str().unwrap()
    }

    // Both sides of a known difference must match, including JSON scalar types.
    #[cfg(any(feature = "api-song", feature = "api-search", feature = "api-register"))]
    fn params_with(&self, js_fields: Value, rust_fields: Value) -> Map<String, Value> {
        let mut params = self.params().clone();
        for (name, value) in js_fields.as_object().unwrap() {
            assert_eq!(params.remove(name).as_ref(), Some(value), "{name}");
        }
        for (name, value) in rust_fields.as_object().unwrap() {
            assert!(
                params.insert(name.clone(), value.clone()).is_none(),
                "{name}"
            );
        }
        params
    }
}

#[cfg(feature = "api-song")]
impl Case {
    fn ids(&self) -> Vec<u64> {
        self.query
            .get("ids")
            .unwrap_or_else(|| &self.query["id"])
            .as_str()
            .unwrap()
            .split(',')
            .map(|id| id.trim().parse().unwrap())
            .collect()
    }

    fn song_id(&self) -> u64 {
        self.text("id").parse().unwrap()
    }

    fn level(&self) -> Level {
        Level::from_wire(self.text("level")).unwrap()
    }
}

#[cfg(any(
    feature = "api-activate",
    feature = "api-album",
    feature = "api-artist",
    feature = "api-broadcast",
    feature = "api-captcha",
    feature = "api-cellphone",
    feature = "api-cloud",
    feature = "api-comment",
    feature = "api-countries",
    feature = "api-creator",
    feature = "api-device",
    feature = "api-dj",
    feature = "api-fanscenter",
    feature = "api-history",
    feature = "api-homepage",
    feature = "api-hot",
    feature = "api-listen",
    feature = "api-listentogether",
    feature = "api-lyric",
    feature = "api-mlog",
    feature = "api-msg",
    feature = "api-music",
    feature = "api-musician",
    feature = "api-mv",
    feature = "api-nickname",
    feature = "api-personal",
    feature = "api-personalized",
    feature = "api-playback",
    feature = "api-playlist",
    feature = "api-playmode",
    feature = "api-program",
    feature = "api-recent",
    feature = "api-recommend",
    feature = "api-record",
    feature = "api-register",
    feature = "api-search",
    feature = "api-sheet",
    feature = "api-simi",
    feature = "api-song",
    feature = "api-style",
    feature = "api-threshold",
    feature = "api-top",
    feature = "api-topic",
    feature = "api-toplist",
    feature = "api-ugc",
    feature = "api-user",
    feature = "api-video",
    feature = "api-vip",
    feature = "api-voice",
    feature = "api-voicelist",
    feature = "api-yunbei",
))]
impl Case {
    fn passthrough_body(&self) -> &Value {
        assert_eq!(self.returned.as_ref().unwrap(), "reply");
        &self.reply.as_ref().unwrap().body
    }
}

fn compare(
    case: &Case,
    builder: &impl RequestBuilder,
    platform: Platform,
    expected: &Map<String, Value>,
) {
    let spec = builder.prepare().unwrap();
    let capture = case.request.as_ref().unwrap();
    assert_eq!(spec.path, capture.path.as_str(), "{} path", spec.label);
    let Some(EnvelopeRef::Id(envelope)) = spec.envelope else {
        panic!("expected a built-in envelope for {}", spec.label);
    };
    assert_eq!(
        envelope.as_str(),
        capture.envelope,
        "{} envelope",
        spec.label
    );
    assert_eq!(
        spec.anti_cheat.as_str(),
        capture.anti_cheat,
        "{} anti-cheat",
        spec.label
    );
    assert_eq!(spec.platform, Some(platform));
    let cookie = if case.query.get("level").and_then(Value::as_str) == Some("vivid") {
        json!({"os": "android", "appver": "9.5.61"})
    } else {
        Value::Null
    };
    assert_eq!(
        capture.cookie, cookie,
        "{} module cookie overrides",
        spec.label
    );

    assert_eq!(
        json!(spec.params).as_object().unwrap(),
        expected,
        "{}",
        spec.label
    );
}

struct FixedRng;
const XEAPI_REQUEST_KEY: [u8; 16] = [8; 16];

impl Rng for FixedRng {
    fn fill(&self, bytes: &mut [u8]) {
        bytes.fill(0);
    }
}

// Replay the module's status, response cookies and body, with the framing
// required by the builder's envelope.
fn replay(case: &'static Case, expected_params: &Map<String, Value>) -> (Client, Session) {
    let reply = case.reply.as_ref().unwrap();
    let capture = case.request.as_ref().unwrap();
    let mut session = Session::new(case.device_id.as_deref().unwrap_or(&FIXTURES.device_id));
    let mut body = serde_json::to_vec(&reply.body).unwrap();
    if capture.envelope == "xeapi" {
        body = ncm_crypto::aes128_ecb_encrypt(ncm_crypto::EAPI_KEY, &body).unwrap();
        session.set_xeapi(ncm_crypto::XeapiServerKey {
            public_key: [7; 32],
            version: "fixture".into(),
            sk: "fixture".into(),
        });
        session.xeapi.as_mut().unwrap().session_key = Some(XEAPI_REQUEST_KEY);
    }
    let mut response = http::Response::builder().status(reply.status);
    for cookie in &reply.cookie {
        response = response.header(http::header::SET_COOKIE, cookie);
    }
    let response = response.body(Bytes::from(body)).unwrap();
    let path = format!(
        "/{}/{}",
        capture.envelope,
        capture.path.strip_prefix("/api/").unwrap()
    );
    let sent = AtomicBool::new(false);
    let expected_params = expected_params.clone();
    let transport = MockTransport::new(move |request| {
        assert_eq!(request.method().as_str(), FIXTURES.method);
        assert_eq!(request.uri().path(), path);
        assert!(
            !sent.swap(true, Ordering::Relaxed),
            "unexpected repeat request"
        );
        compare_wire_params(capture, &expected_params, request);
        response.clone()
    });
    let core = ncm_core::Client::builder()
        .transport(transport)
        .rng(FixedRng)
        .build();
    (Client::from_core(core), session)
}

fn compare_wire_params(
    capture: &Capture,
    expected: &Map<String, Value>,
    request: &http::Request<Bytes>,
) {
    let form = std::str::from_utf8(request.body()).unwrap();
    match capture.envelope.as_str() {
        "eapi" => {
            let plain = ncm_crypto::eapi_decrypt(form.strip_prefix("params=").unwrap()).unwrap();
            let text = std::str::from_utf8(&plain).unwrap();
            let mut fields = text.split(ncm_crypto::EAPI_SEP);
            assert_eq!(fields.next().unwrap(), capture.path);
            let mut params: Map<String, Value> =
                serde_json::from_str(fields.next().unwrap()).unwrap();
            assert!(params.remove("header").unwrap().is_object());
            assert_eq!(&params, expected, "{}", capture.path);
        }
        "weapi" => {
            let mut params = Map::new();
            params.insert("csrf_token".into(), json!(""));
            params.extend(expected.clone());
            // FixedRng selects the first base62 character for every secret-key byte.
            let sealed = ncm_crypto::weapi_seal_with_key(
                &serde_json::to_string(&params).unwrap(),
                &[b'0'; 16],
            )
            .unwrap();
            let encoded = sealed
                .params
                .replace('+', "%2B")
                .replace('/', "%2F")
                .replace('=', "%3D");
            assert_eq!(
                form,
                format!("params={encoded}&encSecKey={}", sealed.enc_sec_key)
            );
        }
        "xeapi" => {
            let (c, _) = form.strip_prefix("C=").unwrap().split_once('&').unwrap();
            let cipher = URL_SAFE_NO_PAD.decode(c).unwrap();
            let masked = ncm_crypto::aes128_ecb_decrypt(&XEAPI_REQUEST_KEY, &cipher).unwrap();
            let inner = ncm_crypto::xeapi_mid_untransform(&masked).unwrap();
            let plain =
                ncm_crypto::aes256_ecb_decrypt(&ncm_crypto::XEAPI_STATIC_KEY, &inner).unwrap();
            let payload: Value = serde_json::from_slice(&plain).unwrap();
            let content = payload["content"].as_str().unwrap();
            let mut fields = BTreeMap::new();
            for (key, value) in form_urlencoded::parse(content.as_bytes()) {
                assert!(fields.insert(key, value).is_none(), "duplicate wire field");
            }
            assert_eq!(fields.len(), expected.len(), "{}", capture.path);
            for (key, value) in expected {
                let expected_text = value
                    .as_str()
                    .map_or_else(|| value.to_string(), str::to_owned);
                assert_eq!(
                    fields[key.as_str()],
                    expected_text,
                    "{} {key}",
                    capture.path
                );
            }
        }
        other => panic!("unexpected envelope for {}: {other}", capture.path),
    }
}

#[cfg(any(
    feature = "api-activate",
    feature = "api-album",
    feature = "api-artist",
    feature = "api-broadcast",
    feature = "api-captcha",
    feature = "api-cellphone",
    feature = "api-cloud",
    feature = "api-comment",
    feature = "api-countries",
    feature = "api-creator",
    feature = "api-device",
    feature = "api-dj",
    feature = "api-fanscenter",
    feature = "api-history",
    feature = "api-homepage",
    feature = "api-hot",
    feature = "api-listen",
    feature = "api-listentogether",
    feature = "api-lyric",
    feature = "api-mlog",
    feature = "api-msg",
    feature = "api-music",
    feature = "api-musician",
    feature = "api-mv",
    feature = "api-nickname",
    feature = "api-personal",
    feature = "api-personalized",
    feature = "api-playback",
    feature = "api-playlist",
    feature = "api-playmode",
    feature = "api-program",
    feature = "api-recent",
    feature = "api-recommend",
    feature = "api-record",
    feature = "api-register",
    feature = "api-search",
    feature = "api-sheet",
    feature = "api-simi",
    feature = "api-song",
    feature = "api-style",
    feature = "api-threshold",
    feature = "api-top",
    feature = "api-topic",
    feature = "api-toplist",
    feature = "api-ugc",
    feature = "api-user",
    feature = "api-video",
    feature = "api-vip",
    feature = "api-voice",
    feature = "api-voicelist",
    feature = "api-yunbei",
))]
async fn check_passthrough<B: RequestBuilder + Send>(
    name: &str,
    build: impl FnOnce(&Client, &Case) -> B,
) {
    let case = &FIXTURES.cases[name];
    let (client, mut session) = replay(case, case.params());
    let builder = build(&client, case);
    compare(case, &builder, Platform::Pc, case.params());
    let mut expected = case.passthrough_body().as_object().unwrap().clone();
    let expected_code = expected.remove("code").unwrap();
    let expected_payload = expected
        .remove("data")
        .or_else(|| expected.remove("result"))
        .unwrap_or(Value::Object(expected));
    // Empty object payloads do not describe the endpoint's response shape.
    if expected_payload
        .as_object()
        .is_some_and(serde_json::Map::is_empty)
    {
        return;
    }
    let response = builder
        .execute(&mut session)
        .await
        .unwrap_or_else(|error| panic!("{name}: {error}"));
    assert_eq!(json!(response.code), expected_code);
    let expected_value = expected_payload.clone();
    let _: B::Response =
        serde_json::from_value(expected_payload).unwrap_or_else(|error| panic!("{name}: {error}"));
    let payload = response.into_result().unwrap();
    if let Some(value) = (Box::new(payload) as Box<dyn Any>).downcast_ref::<Value>() {
        assert_eq!(value, &expected_value, "{name}");
    }
}

#[cfg(feature = "api-song")]
#[test]
fn song_detail_c_preserves_large_integer_ids_duplicates_and_order() {
    let case = &FIXTURES.cases["song_detail"];
    let (client, _) = replay(case, case.params());
    let c = r#"[{"id":9},{"id":9007199254740993},{"id":9},{"id":18446744073709551615}]"#;
    assert_eq!(case.request.as_ref().unwrap().params["c"], c);
    let spec = client.song_detail().ids(case.ids()).prepare().unwrap();
    assert_eq!(spec.params["c"], c);
}

#[cfg(feature = "api-song")]
#[tokio::test]
async fn song_detail_decodes_the_typed_payload() {
    let case = &FIXTURES.cases["song_detail"];
    let (client, mut session) = replay(case, case.params());
    let builder = client.song_detail().ids(case.ids());
    compare(case, &builder, Platform::Pc, case.params());
    let response = builder.execute(&mut session).await.unwrap();
    assert_eq!(response.code, 200);
    let data = response.into_result().unwrap();
    let [song] = data.songs.as_slice() else {
        panic!("expected one song")
    };
    assert_eq!(song.id, 9);
    assert_eq!(song.name.as_deref(), Some("Fixture song"));
    // The committed fixture only carries the fields this test needs. Documented
    // fields that upstream omits must decode as `None`, not fail the request.
    assert!(song.dt.is_none());
    assert!(song.al.is_none());
    let artist = &song.ar.as_ref().unwrap()[0];
    assert_eq!(artist.id, 11);
    assert!(artist.name.is_none());
    assert!(song.h.is_none());
    assert!(
        song.sq.is_none(),
        "absent and null quality both map to None"
    );
    assert_eq!(data.extra["fixtureExtra"], "top-level");

    let privilege = &data.privileges[0];
    assert_eq!(privilege.id, 9);
    assert!(privilege.max_br_level.is_none());
    assert!(privilege.charge_info_list.is_none());
}

#[cfg(feature = "api-song")]
#[tokio::test]
async fn song_metadata_matches_upstream() {
    check_passthrough("song_music_detail", |client, case| {
        client.song_music_detail().song_id(case.song_id())
    })
    .await;
    check_passthrough("song_dynamic_cover", |client, case| {
        client.song_dynamic_cover().song_id(case.song_id())
    })
    .await;
    check_passthrough("song_wiki_summary", |client, case| {
        client.song_wiki_summary().song_id(case.song_id())
    })
    .await;
}

#[cfg(feature = "api-playlist")]
#[tokio::test]
async fn playlist_categories_match_upstream() {
    check_passthrough("playlist_catlist", |client, _| client.playlist_catlist()).await;
    check_passthrough("playlist_hot", |client, _| client.playlist_hot()).await;
}

#[cfg(feature = "api-artist")]
#[tokio::test]
async fn artist_queries_match_upstream() {
    check_passthrough("artist_detail", |client, case| {
        client
            .artist_detail()
            .artist_id(case.text("id").parse().unwrap())
    })
    .await;
    check_passthrough("artist_detail_dynamic", |client, case| {
        client
            .artist_detail_dynamic()
            .artist_id(case.text("id").parse().unwrap())
    })
    .await;
    check_passthrough("artist_top_song", |client, case| {
        client
            .artist_top_song()
            .artist_id(case.text("id").parse().unwrap())
    })
    .await;
    check_passthrough("artist_fans", |client, case| {
        client
            .artist_fans()
            .artist_id(case.text("id").parse().unwrap())
            .limit(case.query["limit"].as_u64().unwrap())
            .offset(case.query["offset"].as_u64().unwrap())
    })
    .await;
    check_passthrough("artist_follow_count", |client, case| {
        client
            .artist_follow_count()
            .artist_id(case.text("id").parse().unwrap())
    })
    .await;
    check_passthrough("artist_songs", |client, case| {
        client
            .artist_songs()
            .artist_id(case.text("id").parse().unwrap())
            .order(case.text("order"))
            .offset(case.query["offset"].as_u64().unwrap())
            .limit(case.query["limit"].as_u64().unwrap())
    })
    .await;
    check_passthrough("artist_songs.defaults", |client, case| {
        client
            .artist_songs()
            .artist_id(case.text("id").parse().unwrap())
    })
    .await;

    for name in [
        "artist_sublist",
        "artist_sublist.explicit",
        "artist_sublist.zero",
    ] {
        check_passthrough(name, |client, case| {
            let mut builder = client.artist_sublist();
            if let Some(limit) = case.query.get("limit") {
                builder = builder.limit(limit.as_u64().unwrap());
            }
            if let Some(offset) = case.query.get("offset") {
                builder = builder.offset(offset.as_u64().unwrap());
            }
            builder
        })
        .await;
    }
}

#[cfg(feature = "api-album")]
#[tokio::test]
async fn album_queries_match_upstream() {
    check_passthrough("album_detail_dynamic", |client, case| {
        client
            .album_detail_dynamic()
            .album_id(case.text("id").parse().unwrap())
    })
    .await;

    for name in [
        "album_sublist",
        "album_sublist.explicit",
        "album_sublist.zero",
    ] {
        check_passthrough(name, |client, case| {
            let mut builder = client.album_sublist();
            if let Some(limit) = case.query.get("limit") {
                builder = builder.limit(limit.as_u64().unwrap());
            }
            if let Some(offset) = case.query.get("offset") {
                builder = builder.offset(offset.as_u64().unwrap());
            }
            builder
        })
        .await;
    }
}

#[cfg(feature = "api-user")]
#[tokio::test]
async fn user_level_matches_upstream() {
    check_passthrough("user_level", |client, _| client.user_level()).await;
}

#[cfg(feature = "api-device")]
#[tokio::test]
async fn device_list_uses_the_upstream_status_filter() {
    check_passthrough("device_list", |client, _| client.device_list()).await;
}

#[cfg(feature = "api-device")]
#[tokio::test]
async fn device_name_is_trimmed_and_preserves_code_only_success() {
    for (name, field) in [
        ("deviceinfo_center_upload", "deviceName"),
        ("deviceinfo_center_upload.alias", "name"),
    ] {
        let case = &FIXTURES.cases[name];
        let (client, mut session) = replay(case, case.params());
        let builder = client
            .device_info_center_upload()
            .device_name(case.text(field));
        compare(case, &builder, Platform::Pc, case.params());
        assert!(!builder.prepare().unwrap().idempotent);
        let response = builder.execute(&mut session).await.unwrap();
        let body = case.passthrough_body();
        assert_eq!(json!(response.code), body["code"]);
        assert_eq!(
            response.into_optional_result().unwrap().as_ref(),
            body.get("data"),
            "{name}"
        );
    }
}

#[cfg(feature = "api-device")]
#[tokio::test]
async fn blank_device_names_fail_before_transport() {
    let case = &FIXTURES.cases["deviceinfo_center_upload.blank"];
    assert!(case.request.is_none());
    let rejected = case.rejected.as_ref().unwrap();
    assert_eq!(rejected["status"], 400);
    assert_eq!(rejected["body"]["code"], 400);
    let transport = MockTransport::new(|_| panic!("blank device name reached the transport"));
    let client = Client::from_core(ncm_core::Client::builder().transport(transport).build());
    let mut session = Session::new(&FIXTURES.device_id);
    for name in [case.text("deviceName"), ""] {
        let result = client
            .device_info_center_upload()
            .device_name(name)
            .execute(&mut session)
            .await;
        assert!(
            matches!(result, Err(ncm_core::Error::Build(message)) if message.contains("device_name"))
        );
    }
}

#[cfg(feature = "api-user")]
#[tokio::test]
async fn listening_rank_preserves_the_requested_period() {
    for name in ["user_record", "user_record.week"] {
        check_passthrough(name, |client, case| {
            let mut builder = client
                .user_record()
                .user_id(case.query["uid"].as_str().unwrap().parse().unwrap());
            if let Some(period) = case.query.get("type") {
                builder = builder
                    .period(ncm_api::ListeningPeriod::from_wire(period.as_str().unwrap()).unwrap());
            }
            builder
        })
        .await;
    }
}

#[cfg(feature = "api-playback")]
#[tokio::test]
async fn recent_songs_limit_matches_upstream() {
    for name in ["record_recent_song", "record_recent_song.explicit"] {
        check_passthrough(name, |client, case| {
            client
                .playback_recent_songs()
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
    }
}

#[cfg(feature = "api-song")]
#[tokio::test]
async fn song_url_id_encoding_bitrate_and_request_order() {
    for name in ["song_url", "song_url.explicit"] {
        let case = &FIXTURES.cases[name];
        let expected = case.params_with(json!({"ids": "[\"9\",\"4\"]"}), json!({"ids": "[9,4]"}));
        let (client, mut session) = replay(case, &expected);
        let mut builder = client.song_url().ids(case.ids());
        if let Some(br) = case.query.get("br") {
            builder = builder.br(br.as_u64().unwrap());
        }
        compare(case, &builder, Platform::Pc, &expected);
        let items = builder
            .execute(&mut session)
            .await
            .unwrap()
            .into_result()
            .unwrap();
        let rust_ids: Vec<_> = items.iter().map(|song| song.id).collect();
        let returned = &case.returned.as_ref().unwrap()["body"]["data"];
        assert_eq!(returned, &json!([{"id": 9}, {"id": 4}]));
        assert_eq!(rust_ids, case.ids());
    }
}

#[cfg(feature = "api-song")]
#[tokio::test]
async fn song_url_v1_level_defaults() {
    let case = &FIXTURES.cases["song_url_v1.sky"];
    let expected = case.params();
    let (client, mut session) = replay(case, expected);
    let builder = client.song_url_v1().ids(case.ids()).level(case.level());
    compare(case, &builder, Platform::Android, expected);
    let items = builder
        .execute(&mut session)
        .await
        .unwrap()
        .into_result()
        .unwrap();
    let [item] = items.as_slice() else {
        panic!("expected one track")
    };
    assert_eq!(
        json!([{"id": item.id, "url": item.url, "encodeType": item.encode_type, "fixtureExtra": item.extra["fixtureExtra"]}]),
        case.passthrough_body()["data"]
    );

    let case = &FIXTURES.cases["song_url_v1.vivid"];
    let builder = client.song_url_v1().ids(case.ids()).level(case.level());
    let expected = case.params();
    compare(case, &builder, Platform::Android, expected);
}

#[cfg(feature = "api-song")]
#[tokio::test]
async fn download_url_v1_immersion_and_profile() {
    let case = &FIXTURES.cases["song_download_url_v1"];
    let expected = case.params();
    let (client, mut session) = replay(case, expected);
    let builder = client
        .song_download_url()
        .song_id(case.song_id())
        .level(case.level());
    compare(case, &builder, Platform::Android, expected);
    let item = builder
        .execute(&mut session)
        .await
        .unwrap()
        .into_result()
        .unwrap();
    assert_eq!(
        json!({"id": item.id, "url": item.url}),
        case.passthrough_body()["data"]
    );
}

#[cfg(feature = "api-search")]
mod search {
    use super::*;

    fn number(case: &Case, key: &str) -> u64 {
        case.query[key].as_u64().unwrap()
    }

    #[tokio::test]
    async fn ordinary_voice_and_cloud_search_match_the_module_routes() {
        check_passthrough("search", |client, case| {
            client
                .search_get()
                .keyword(case.text("keywords"))
                .search_type(SearchType::Song)
        })
        .await;
        check_passthrough("search.explicit", |client, case| {
            client
                .search_get()
                .keyword(case.text("keywords"))
                .search_type(SearchType::Artist)
                .limit(number(case, "limit"))
                .offset(number(case, "offset"))
        })
        .await;
        check_passthrough("search.zero", |client, case| {
            client
                .search_get()
                .keyword(case.text("keywords"))
                .search_type(SearchType::Song)
                .limit(number(case, "limit"))
        })
        .await;
        check_passthrough("search.voice", |client, case| {
            client.search_voice().keyword(case.text("keywords"))
        })
        .await;
        check_passthrough("search.voice.explicit", |client, case| {
            client
                .search_voice()
                .keyword(case.text("keywords"))
                .limit(number(case, "limit"))
                .offset(number(case, "offset"))
        })
        .await;
        check_passthrough("cloudsearch", |client, case| {
            client.search_cloud().keyword(case.text("keywords"))
        })
        .await;
        check_passthrough("cloudsearch.explicit", |client, case| {
            client
                .search_cloud()
                .keyword(case.text("keywords"))
                .search_type(SearchType::Artist)
                .limit(number(case, "limit"))
                .offset(number(case, "offset"))
        })
        .await;
    }

    #[tokio::test]
    async fn default_and_trending_searches_match_their_modules() {
        check_passthrough("search_default", |client, _| client.search_default()).await;
        check_passthrough("search_hot", |client, _| client.search_hot()).await;
        check_passthrough("search_hot_detail", |client, _| client.search_hot_detail()).await;
    }

    #[tokio::test]
    async fn multimatch_and_lyric_search_handle_optional_inputs() {
        check_passthrough("search_multimatch", |client, _| client.search_multimatch()).await;
        for name in ["search_multimatch.explicit", "search_multimatch.zero"] {
            check_passthrough(name, |client, case| {
                client
                    .search_multimatch()
                    .keyword(case.text("keywords"))
                    .search_type(number(case, "type"))
            })
            .await;
        }
        check_passthrough("search_lyric", |client, _| client.search_lyric()).await;
        check_passthrough("search_lyric.explicit", |client, case| {
            client
                .search_lyric()
                .keyword(case.text("keyword"))
                .limit(number(case, "limit"))
                .offset(number(case, "offset"))
        })
        .await;
    }

    #[tokio::test]
    async fn lyric_http_query_strings_differ_from_typed_numeric_pagination() {
        let case = &FIXTURES.cases["search_lyric.http_strings"];
        // JavaScript receives two nonempty HTTP strings. The Rust setters receive numbers.
        let expected = case.params_with(
            json!({"limit": "0", "offset": "5"}),
            json!({"limit": 30, "offset": 5}),
        );
        let (client, mut session) = replay(case, &expected);
        let builder = client
            .search_lyric()
            .keyword(case.text("keywords"))
            .limit(case.text("limit").parse().unwrap())
            .offset(case.text("offset").parse().unwrap());
        compare(case, &builder, Platform::Pc, &expected);
        let response = builder.execute(&mut session).await.unwrap();
        let body = case.passthrough_body();
        assert_eq!(json!(response.code), body["code"]);
        let data = response.into_result().unwrap();
        assert_eq!(data.more, body["data"]["more"].as_bool());
    }

    #[tokio::test]
    async fn song_list_pagination_and_scene_match_the_module() {
        check_passthrough("search_song_list_page", |client, case| {
            client
                .search_song_list_page()
                .keyword(case.text("keywords"))
        })
        .await;
        check_passthrough("search_song_list_page.explicit", |client, case| {
            client
                .search_song_list_page()
                .keyword(case.text("keyword"))
                .limit(number(case, "limit"))
                .offset(number(case, "offset"))
                .scene(case.text("scene"))
        })
        .await;
        check_passthrough("search_song_list_page.falsy", |client, case| {
            client
                .search_song_list_page()
                .keyword(case.text("keywords"))
                .limit(number(case, "limit"))
                .scene(case.text("scene"))
        })
        .await;
    }

    #[tokio::test]
    async fn suggestions_match_each_desktop_and_mobile_route() {
        check_passthrough("search_suggest", |client, case| {
            client.search_suggest().keyword(case.text("keywords"))
        })
        .await;
        check_passthrough("search_suggest.mobile", |client, case| {
            client
                .search_suggest_legacy_mobile()
                .keyword(case.text("keywords"))
        })
        .await;
        check_passthrough("search_suggest_pc", |client, case| {
            client.search_suggest_pc().keyword(case.text("keyword"))
        })
        .await;
        check_passthrough("search_suggest_pc.only_alias", |client, _| {
            client.search_suggest_pc()
        })
        .await;
        check_passthrough("search_suggest_mobile", |client, case| {
            client
                .search_suggest_mobile()
                .keyword(case.text("keywords"))
        })
        .await;
    }
}

#[cfg(feature = "api-playlist")]
#[tokio::test]
async fn playlist_detail_optional_pagination() {
    check_passthrough("playlist_detail", |client, case| {
        client
            .playlist_detail()
            .playlist_id(case.text("id").parse().unwrap())
    })
    .await;
    check_passthrough("playlist_detail.explicit", |client, case| {
        let recent_subscriber_count = case.query["s"]
            .as_u64()
            .or_else(|| case.query["s"].as_str()?.parse().ok())
            .unwrap();
        client
            .playlist_detail()
            .playlist_id(case.text("id").parse().unwrap())
            .recent_subscriber_count(recent_subscriber_count)
    })
    .await;
}

#[cfg(feature = "api-user")]
#[tokio::test]
async fn user_account_preserves_the_business_code_before_mapping_the_error() {
    let case = &FIXTURES.cases["user_account"];
    let (client, mut session) = replay(case, case.params());
    let builder = client.user_account();
    compare(case, &builder, Platform::Pc, case.params());
    let response = builder.execute(&mut session).await.unwrap();
    assert_eq!(
        json!({"code": response.code, "msg": response.message()}),
        *case.passthrough_body()
    );
    assert!(matches!(
        response.into_result(),
        Err(Error::AuthRequired { code: 301 })
    ));
}

#[cfg(feature = "api-comment")]
#[tokio::test]
async fn comment_add_resource_identifiers_and_code_only_success() {
    for (kind, name) in [
        "comment_add.type0",
        "comment_add.type1",
        "comment_add",
        "comment_add.type3",
        "comment_add.type4",
        "comment_add.type5",
        "comment_add.type6",
        "comment_add.type7",
    ]
    .into_iter()
    .enumerate()
    {
        let case = &FIXTURES.cases[name];
        let mut wire = case.params().clone();
        wire.insert("checkToken".into(), json!("fixture"));
        let (client, mut session) = replay(case, &wire);
        let builder = client
            .comment_add()
            .resource_id(case.text("id").to_owned())
            .resource_type(kind as u64)
            .content(case.text("content"));
        compare(case, &builder, Platform::Android, case.params());
        assert!(!builder.prepare().unwrap().idempotent);
        let response = builder
            .header_str("X-antiCheatToken", "fixture")
            .execute(&mut session)
            .await
            .unwrap();
        response.check_code().unwrap();
        assert_eq!(json!({"code": response.code}), *case.passthrough_body());
        assert_eq!(response.into_optional_result().unwrap(), None);
    }
}

#[cfg(feature = "api-comment")]
#[tokio::test]
async fn comment_text_and_hotwall_match_upstream() {
    check_passthrough("comment_default_text", |client, case| {
        client
            .comment_default_text()
            .thread_id(case.text("threadId"))
    })
    .await;
    check_passthrough("comment_hotwall_square_info", |client, _| {
        client.comment_hotwall_square_info()
    })
    .await;
}

#[cfg(feature = "api-register")]
#[tokio::test]
async fn registration_username_and_response_cookie() {
    let default = &FIXTURES.cases["register_anonimous"];
    let base64 = &FIXTURES.cases["register_anonimous.base64"];
    // The inner digest contains both alphabet-dependent characters. The outer
    // username uses padded standard Base64 in both profiles.
    for case in [default, base64] {
        let expected = case.params();
        let (client, mut session) = replay(case, expected);
        let builder = client
            .register_anonimous()
            .username(ncm_crypto::anonymous_username(&session.device_id));
        compare(case, &builder, Platform::Android, expected);
        let data = builder
            .execute(&mut session)
            .await
            .unwrap()
            .into_result()
            .unwrap();
        let returned = &case.returned.as_ref().unwrap()["body"];
        assert_eq!(returned["cookie"], "fixture=one");
        assert_eq!(data.token.as_deref(), returned["token"].as_str());
        assert_eq!(session.cookies["fixture"], "one");
    }
}
#[cfg(any(
    feature = "api-activate",
    feature = "api-album",
    feature = "api-artist",
    feature = "api-broadcast",
    feature = "api-captcha",
    feature = "api-cellphone",
    feature = "api-cloud",
    feature = "api-countries",
    feature = "api-creator",
    feature = "api-dj",
    feature = "api-fanscenter",
    feature = "api-history",
    feature = "api-homepage",
    feature = "api-hot",
    feature = "api-listen",
    feature = "api-listentogether",
    feature = "api-lyric",
    feature = "api-mlog",
    feature = "api-msg",
    feature = "api-music",
    feature = "api-musician",
    feature = "api-mv",
    feature = "api-nickname",
    feature = "api-personal",
    feature = "api-personalized",
    feature = "api-playlist",
    feature = "api-playmode",
    feature = "api-program",
    feature = "api-recent",
    feature = "api-recommend",
    feature = "api-record",
    feature = "api-sheet",
    feature = "api-simi",
    feature = "api-song",
    feature = "api-style",
    feature = "api-threshold",
    feature = "api-top",
    feature = "api-topic",
    feature = "api-toplist",
    feature = "api-ugc",
    feature = "api-user",
    feature = "api-video",
    feature = "api-vip",
    feature = "api-voice",
    feature = "api-voicelist",
    feature = "api-yunbei"
))]
#[tokio::test]
async fn migrated_single_request_apis_match_upstream() {
    #[cfg(feature = "api-activate")]
    {
        check_passthrough("activate_init_profile.explicit", |client, case| {
            client
                .activate_init_profile()
                .nickname(case.text("nickname"))
        })
        .await;
        check_passthrough("activate_init_profile.defaults", |client, case| {
            client
                .activate_init_profile()
                .nickname(case.text("nickname"))
        })
        .await;
    }
    #[cfg(feature = "api-album")]
    {
        check_passthrough("album_detail.explicit", |client, case| {
            client
                .album_detail()
                .album_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("album_detail.defaults", |client, case| {
            client
                .album_detail()
                .album_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("album_list.explicit", |client, case| {
            client
                .album_list()
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
                .area(case.text("area"))
                .type_(case.text("type"))
        })
        .await;
        check_passthrough("album_list.defaults", |client, case| {
            client.album_list().type_(case.text("type"))
        })
        .await;
        check_passthrough("album_list_style.explicit", |client, case| {
            client
                .album_list_style()
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
                .area(case.text("area"))
        })
        .await;
        check_passthrough("album_list_style.defaults", |client, _case| {
            client.album_list_style()
        })
        .await;
        check_passthrough("album_new.explicit", |client, case| {
            client
                .album_new()
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
                .area(case.text("area"))
        })
        .await;
        check_passthrough("album_new.defaults", |client, _case| client.album_new()).await;
        check_passthrough("album_newest.explicit", |client, _case| {
            client.album_newest()
        })
        .await;
        check_passthrough("album_newest.defaults", |client, _case| {
            client.album_newest()
        })
        .await;
        check_passthrough("album_privilege.explicit", |client, case| {
            client
                .album_privilege()
                .album_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("album_privilege.defaults", |client, case| {
            client
                .album_privilege()
                .album_id(case.text("id").parse().unwrap())
        })
        .await;
    }
    #[cfg(feature = "api-artist")]
    {
        check_passthrough("artist_desc.explicit", |client, case| {
            client
                .artist_desc()
                .artist_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("artist_desc.defaults", |client, case| {
            client
                .artist_desc()
                .artist_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("artist_mv.explicit", |client, case| {
            client
                .artist_mv()
                .artist_id(case.text("id").parse().unwrap())
                .limit(case.text("limit").parse().unwrap())
                .offset(case.text("offset").parse().unwrap())
        })
        .await;
        check_passthrough("artist_mv.defaults", |client, case| {
            client
                .artist_mv()
                .artist_id(case.text("id").parse().unwrap())
                .limit(case.text("limit").parse().unwrap())
                .offset(case.text("offset").parse().unwrap())
        })
        .await;
    }
    #[cfg(feature = "api-broadcast")]
    {
        check_passthrough("broadcast_category_region_get.explicit", |client, _case| {
            client.broadcast_category_region_get()
        })
        .await;
        check_passthrough("broadcast_category_region_get.defaults", |client, _case| {
            client.broadcast_category_region_get()
        })
        .await;
        check_passthrough("broadcast_channel_currentinfo.explicit", |client, case| {
            client
                .broadcast_channel_currentinfo()
                .id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("broadcast_channel_currentinfo.defaults", |client, case| {
            client
                .broadcast_channel_currentinfo()
                .id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("broadcast_channel_list.explicit", |client, case| {
            client
                .broadcast_channel_list()
                .category_id(case.query["categoryId"].clone())
                .region_id(case.query["regionId"].clone())
                .limit(case.query["limit"].clone())
                .last_id(case.query["lastId"].clone())
                .score(case.text("score"))
        })
        .await;
        check_passthrough("broadcast_channel_list.defaults", |client, _case| {
            client.broadcast_channel_list()
        })
        .await;
    }
    #[cfg(feature = "api-captcha")]
    {
        check_passthrough("captcha_sent.explicit", |client, case| {
            client
                .captcha_sent()
                .ctcode(case.text("ctcode"))
                .phone(case.text("phone"))
        })
        .await;
        check_passthrough("captcha_sent.defaults", |client, case| {
            client.captcha_sent().phone(case.text("phone"))
        })
        .await;
        check_passthrough("captcha_verify.explicit", |client, case| {
            client
                .captcha_verify()
                .ctcode(case.text("ctcode"))
                .phone(case.text("phone"))
                .captcha(case.text("captcha"))
        })
        .await;
        check_passthrough("captcha_verify.defaults", |client, case| {
            client
                .captcha_verify()
                .phone(case.text("phone"))
                .captcha(case.text("captcha"))
        })
        .await;
    }
    #[cfg(feature = "api-cellphone")]
    {
        check_passthrough("cellphone_existence_check.explicit", |client, case| {
            client
                .cellphone_existence_check()
                .phone(case.text("phone"))
                .countrycode(case.text("countrycode"))
        })
        .await;
        check_passthrough("cellphone_existence_check.defaults", |client, case| {
            client
                .cellphone_existence_check()
                .phone(case.text("phone"))
                .countrycode(case.text("countrycode"))
        })
        .await;
    }
    #[cfg(feature = "api-cloud")]
    {
        check_passthrough("cloud_lyric_get.explicit", |client, case| {
            client
                .cloud_lyric_get()
                .user_id(case.text("uid").parse().unwrap())
                .song_id(case.text("sid").parse().unwrap())
        })
        .await;
        check_passthrough("cloud_lyric_get.defaults", |client, case| {
            client
                .cloud_lyric_get()
                .user_id(case.text("uid").parse().unwrap())
                .song_id(case.text("sid").parse().unwrap())
        })
        .await;
        check_passthrough("cloud_match.explicit", |client, case| {
            client
                .cloud_match()
                .user_id(case.text("uid").parse().unwrap())
                .song_id(case.text("sid").parse().unwrap())
                .asid(case.text("asid").parse().unwrap())
        })
        .await;
        check_passthrough("cloud_match.defaults", |client, case| {
            client
                .cloud_match()
                .user_id(case.text("uid").parse().unwrap())
                .song_id(case.text("sid").parse().unwrap())
                .asid(case.text("asid").parse().unwrap())
        })
        .await;
    }
    #[cfg(feature = "api-countries")]
    {
        check_passthrough("countries_code_list.explicit", |client, _case| {
            client.countries_code_list()
        })
        .await;
        check_passthrough("countries_code_list.defaults", |client, _case| {
            client.countries_code_list()
        })
        .await;
    }
    #[cfg(feature = "api-creator")]
    {
        check_passthrough("creator_authinfo_get.explicit", |client, _case| {
            client.creator_authinfo_get()
        })
        .await;
        check_passthrough("creator_authinfo_get.defaults", |client, _case| {
            client.creator_authinfo_get()
        })
        .await;
    }
    #[cfg(feature = "api-dj")]
    {
        check_passthrough("dj_banner.explicit", |client, _case| client.dj_banner()).await;
        check_passthrough("dj_banner.defaults", |client, _case| client.dj_banner()).await;
        check_passthrough("dj_category_excludehot.explicit", |client, _case| {
            client.dj_category_excludehot()
        })
        .await;
        check_passthrough("dj_category_excludehot.defaults", |client, _case| {
            client.dj_category_excludehot()
        })
        .await;
        check_passthrough("dj_category_recommend.explicit", |client, _case| {
            client.dj_category_recommend()
        })
        .await;
        check_passthrough("dj_category_recommend.defaults", |client, _case| {
            client.dj_category_recommend()
        })
        .await;
        check_passthrough("dj_catelist.explicit", |client, _case| client.dj_catelist()).await;
        check_passthrough("dj_catelist.defaults", |client, _case| client.dj_catelist()).await;
        check_passthrough("dj_detail.explicit", |client, case| {
            client
                .dj_detail()
                .radio_id(case.text("rid").parse().unwrap())
        })
        .await;
        check_passthrough("dj_detail.defaults", |client, case| {
            client
                .dj_detail()
                .radio_id(case.text("rid").parse().unwrap())
        })
        .await;
        check_passthrough("dj_difm_all_style_channel.explicit", |client, case| {
            client
                .dj_difm_all_style_channel()
                .sources(case.text("sources"))
        })
        .await;
        check_passthrough("dj_difm_all_style_channel.defaults", |client, _case| {
            client.dj_difm_all_style_channel()
        })
        .await;
        check_passthrough("dj_difm_playing_tracks_list.explicit", |client, case| {
            client
                .dj_difm_playing_tracks_list()
                .limit(case.query["limit"].as_u64().unwrap())
                .source(case.query["source"].as_u64().unwrap())
                .channel_id(case.text("channelId").parse().unwrap())
        })
        .await;
        check_passthrough("dj_difm_playing_tracks_list.defaults", |client, case| {
            client
                .dj_difm_playing_tracks_list()
                .channel_id(case.text("channelId").parse().unwrap())
        })
        .await;
        check_passthrough("dj_hot.explicit", |client, case| {
            client
                .dj_hot()
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("dj_hot.defaults", |client, _case| client.dj_hot()).await;
        check_passthrough("dj_paygift.explicit", |client, case| {
            client
                .dj_paygift()
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("dj_paygift.defaults", |client, _case| client.dj_paygift()).await;
        check_passthrough("dj_personalize_recommend.explicit", |client, case| {
            client
                .dj_personalize_recommend()
                .limit(case.text("limit").parse().unwrap())
        })
        .await;
        check_passthrough("dj_personalize_recommend.defaults", |client, case| {
            client
                .dj_personalize_recommend()
                .limit(case.text("limit").parse().unwrap())
        })
        .await;
        check_passthrough("dj_program.explicit", |client, case| {
            client
                .dj_program()
                .radio_id(case.text("rid").parse().unwrap())
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
                .asc(case.query["asc"].as_bool().unwrap())
        })
        .await;
        check_passthrough("dj_program.defaults", |client, case| {
            client
                .dj_program()
                .radio_id(case.text("rid").parse().unwrap())
        })
        .await;
        check_passthrough("dj_program_detail.explicit", |client, case| {
            client
                .dj_program_detail()
                .radio_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("dj_program_detail.defaults", |client, case| {
            client
                .dj_program_detail()
                .radio_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("dj_program_toplist.explicit", |client, case| {
            client
                .dj_program_toplist()
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("dj_program_toplist.defaults", |client, _case| {
            client.dj_program_toplist()
        })
        .await;
        check_passthrough("dj_program_toplist_hours.explicit", |client, case| {
            client
                .dj_program_toplist_hours()
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("dj_program_toplist_hours.defaults", |client, _case| {
            client.dj_program_toplist_hours()
        })
        .await;
        check_passthrough("dj_radio_hot.explicit", |client, case| {
            client
                .dj_radio_hot()
                .cate_id(case.text("cateId").parse().unwrap())
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("dj_radio_hot.defaults", |client, case| {
            client
                .dj_radio_hot()
                .cate_id(case.text("cateId").parse().unwrap())
        })
        .await;
        check_passthrough("dj_recommend.explicit", |client, _case| {
            client.dj_recommend()
        })
        .await;
        check_passthrough("dj_recommend.defaults", |client, _case| {
            client.dj_recommend()
        })
        .await;
        check_passthrough("dj_recommend_type.explicit", |client, case| {
            client.dj_recommend_type().type_(case.text("type"))
        })
        .await;
        check_passthrough("dj_recommend_type.defaults", |client, case| {
            client.dj_recommend_type().type_(case.text("type"))
        })
        .await;
        check_passthrough("dj_sublist.explicit", |client, case| {
            client
                .dj_sublist()
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("dj_sublist.defaults", |client, _case| client.dj_sublist()).await;
        check_passthrough("dj_subscriber.explicit", |client, case| {
            client
                .dj_subscriber()
                .time(case.text("time"))
                .radio_id(case.text("id").parse().unwrap())
                .limit(case.text("limit").parse().unwrap())
        })
        .await;
        check_passthrough("dj_subscriber.defaults", |client, case| {
            client
                .dj_subscriber()
                .radio_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("dj_today_perfered.explicit", |client, case| {
            client
                .dj_today_perfered()
                .page(case.query["page"].as_u64().unwrap())
        })
        .await;
        check_passthrough("dj_today_perfered.defaults", |client, _case| {
            client.dj_today_perfered()
        })
        .await;
        check_passthrough("dj_toplist_hours.explicit", |client, case| {
            client
                .dj_toplist_hours()
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("dj_toplist_hours.defaults", |client, _case| {
            client.dj_toplist_hours()
        })
        .await;
        check_passthrough("dj_toplist_newcomer.explicit", |client, case| {
            client
                .dj_toplist_newcomer()
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("dj_toplist_newcomer.defaults", |client, _case| {
            client.dj_toplist_newcomer()
        })
        .await;
        check_passthrough("dj_toplist_pay.explicit", |client, case| {
            client
                .dj_toplist_pay()
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("dj_toplist_pay.defaults", |client, _case| {
            client.dj_toplist_pay()
        })
        .await;
        check_passthrough("dj_toplist_popular.explicit", |client, case| {
            client
                .dj_toplist_popular()
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("dj_toplist_popular.defaults", |client, _case| {
            client.dj_toplist_popular()
        })
        .await;
    }
    #[cfg(feature = "api-fanscenter")]
    {
        check_passthrough("fanscenter_basicinfo_age_get.explicit", |client, _case| {
            client.fanscenter_basicinfo_age_get()
        })
        .await;
        check_passthrough("fanscenter_basicinfo_age_get.defaults", |client, _case| {
            client.fanscenter_basicinfo_age_get()
        })
        .await;
        check_passthrough(
            "fanscenter_basicinfo_gender_get.explicit",
            |client, _case| client.fanscenter_basicinfo_gender_get(),
        )
        .await;
        check_passthrough(
            "fanscenter_basicinfo_gender_get.defaults",
            |client, _case| client.fanscenter_basicinfo_gender_get(),
        )
        .await;
        check_passthrough(
            "fanscenter_basicinfo_province_get.explicit",
            |client, _case| client.fanscenter_basicinfo_province_get(),
        )
        .await;
        check_passthrough(
            "fanscenter_basicinfo_province_get.defaults",
            |client, _case| client.fanscenter_basicinfo_province_get(),
        )
        .await;
        check_passthrough("fanscenter_overview_get.explicit", |client, _case| {
            client.fanscenter_overview_get()
        })
        .await;
        check_passthrough("fanscenter_overview_get.defaults", |client, _case| {
            client.fanscenter_overview_get()
        })
        .await;
        check_passthrough("fanscenter_trend_list.explicit", |client, case| {
            client
                .fanscenter_trend_list()
                .start_time(case.text("startTime"))
                .end_time(case.text("endTime"))
                .type_(case.query["type"].clone())
        })
        .await;
        check_passthrough("fanscenter_trend_list.defaults", |client, case| {
            client
                .fanscenter_trend_list()
                .start_time(case.text("startTime"))
                .end_time(case.text("endTime"))
        })
        .await;
    }
    #[cfg(feature = "api-history")]
    {
        check_passthrough("history_recommend_songs.explicit", |client, _case| {
            client.history_recommend_songs()
        })
        .await;
        check_passthrough("history_recommend_songs.defaults", |client, _case| {
            client.history_recommend_songs()
        })
        .await;
        check_passthrough("history_recommend_songs_detail.explicit", |client, case| {
            client
                .history_recommend_songs_detail()
                .date(case.text("date"))
        })
        .await;
        check_passthrough(
            "history_recommend_songs_detail.defaults",
            |client, _case| client.history_recommend_songs_detail(),
        )
        .await;
    }
    #[cfg(feature = "api-homepage")]
    {
        check_passthrough("homepage_block_page.explicit", |client, case| {
            client
                .homepage_block_page()
                .refresh(case.query["refresh"].as_bool().unwrap())
                .cursor(case.text("cursor"))
        })
        .await;
        check_passthrough("homepage_block_page.defaults", |client, case| {
            client.homepage_block_page().cursor(case.text("cursor"))
        })
        .await;
        check_passthrough("homepage_dragon_ball.explicit", |client, _case| {
            client.homepage_dragon_ball()
        })
        .await;
        check_passthrough("homepage_dragon_ball.defaults", |client, _case| {
            client.homepage_dragon_ball()
        })
        .await;
    }
    #[cfg(feature = "api-hot")]
    {
        check_passthrough("hot_topic.explicit", |client, case| {
            client
                .hot_topic()
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("hot_topic.defaults", |client, _case| client.hot_topic()).await;
    }
    #[cfg(feature = "api-listen")]
    {
        check_passthrough("listen_data_today_song.explicit", |client, _case| {
            client.listen_data_today_song()
        })
        .await;
        check_passthrough("listen_data_today_song.defaults", |client, _case| {
            client.listen_data_today_song()
        })
        .await;
        check_passthrough("listen_data_total.explicit", |client, _case| {
            client.listen_data_total()
        })
        .await;
        check_passthrough("listen_data_total.defaults", |client, _case| {
            client.listen_data_total()
        })
        .await;
    }
    #[cfg(feature = "api-listentogether")]
    {
        check_passthrough("listentogether_heatbeat.explicit", |client, case| {
            client
                .listentogether_heatbeat()
                .room_id(case.text("roomId").parse().unwrap())
                .song_id(case.text("songId").parse().unwrap())
                .play_status(case.text("playStatus"))
                .progress(case.text("progress").parse().unwrap())
        })
        .await;
        check_passthrough("listentogether_heatbeat.defaults", |client, case| {
            client
                .listentogether_heatbeat()
                .room_id(case.text("roomId").parse().unwrap())
                .song_id(case.text("songId").parse().unwrap())
                .play_status(case.text("playStatus"))
                .progress(case.text("progress").parse().unwrap())
        })
        .await;
        check_passthrough("listentogether_room_check.explicit", |client, case| {
            client
                .listentogether_room_check()
                .room_id(case.text("roomId").parse().unwrap())
        })
        .await;
        check_passthrough("listentogether_room_check.defaults", |client, case| {
            client
                .listentogether_room_check()
                .room_id(case.text("roomId").parse().unwrap())
        })
        .await;
        check_passthrough("listentogether_status.explicit", |client, _case| {
            client.listentogether_status()
        })
        .await;
        check_passthrough("listentogether_status.defaults", |client, _case| {
            client.listentogether_status()
        })
        .await;
        check_passthrough(
            "listentogether_sync_playlist_get.explicit",
            |client, case| {
                client
                    .listentogether_sync_playlist_get()
                    .room_id(case.text("roomId").parse().unwrap())
            },
        )
        .await;
        check_passthrough(
            "listentogether_sync_playlist_get.defaults",
            |client, case| {
                client
                    .listentogether_sync_playlist_get()
                    .room_id(case.text("roomId").parse().unwrap())
            },
        )
        .await;
    }
    #[cfg(feature = "api-lyric")]
    {
        check_passthrough("lyric.explicit", |client, case| {
            client.lyric_get().id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("lyric.defaults", |client, case| {
            client.lyric_get().id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("lyric_new.explicit", |client, case| {
            client.lyric_new().id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("lyric_new.defaults", |client, case| {
            client.lyric_new().id(case.text("id").parse().unwrap())
        })
        .await;
    }
    #[cfg(feature = "api-mlog")]
    {
        check_passthrough("mlog_to_video.explicit", |client, case| {
            client.mlog_to_video().mlog_id(case.text("id"))
        })
        .await;
        check_passthrough("mlog_to_video.defaults", |client, case| {
            client.mlog_to_video().mlog_id(case.text("id"))
        })
        .await;
        check_passthrough("mlog_url.explicit", |client, case| {
            client
                .mlog_url()
                .mlog_id(case.text("id"))
                .res(case.query["res"].as_u64().unwrap())
        })
        .await;
        check_passthrough("mlog_url.defaults", |client, case| {
            client.mlog_url().mlog_id(case.text("id"))
        })
        .await;
    }
    #[cfg(feature = "api-msg")]
    {
        check_passthrough("msg_forwards.explicit", |client, case| {
            client
                .msg_forwards()
                .offset(case.query["offset"].as_u64().unwrap())
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("msg_forwards.defaults", |client, _case| {
            client.msg_forwards()
        })
        .await;
        check_passthrough("msg_private.explicit", |client, case| {
            client
                .msg_private()
                .offset(case.query["offset"].as_u64().unwrap())
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("msg_private.defaults", |client, _case| client.msg_private()).await;
        check_passthrough("msg_private_history.explicit", |client, case| {
            client
                .msg_private_history()
                .user_id(case.text("uid").parse().unwrap())
                .limit(case.query["limit"].as_u64().unwrap())
                .before(case.query["before"].as_u64().unwrap())
        })
        .await;
        check_passthrough("msg_private_history.defaults", |client, case| {
            client
                .msg_private_history()
                .user_id(case.text("uid").parse().unwrap())
        })
        .await;
        check_passthrough("msg_recentcontact.explicit", |client, _case| {
            client.msg_recentcontact()
        })
        .await;
        check_passthrough("msg_recentcontact.defaults", |client, _case| {
            client.msg_recentcontact()
        })
        .await;
    }
    #[cfg(feature = "api-music")]
    {
        check_passthrough("music_first_listen_info.explicit", |client, case| {
            client
                .music_first_listen_info()
                .id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("music_first_listen_info.defaults", |client, case| {
            client
                .music_first_listen_info()
                .id(case.text("id").parse().unwrap())
        })
        .await;
    }
    #[cfg(feature = "api-musician")]
    {
        check_passthrough("musician_cloudbean.explicit", |client, _case| {
            client.musician_cloudbean()
        })
        .await;
        check_passthrough("musician_cloudbean.defaults", |client, _case| {
            client.musician_cloudbean()
        })
        .await;
        check_passthrough("musician_cloudbean_obtain.explicit", |client, case| {
            client
                .musician_cloudbean_obtain()
                .id(case.text("id").parse().unwrap())
                .period(case.text("period"))
        })
        .await;
        check_passthrough("musician_cloudbean_obtain.defaults", |client, case| {
            client
                .musician_cloudbean_obtain()
                .id(case.text("id").parse().unwrap())
                .period(case.text("period"))
        })
        .await;
        check_passthrough("musician_data_overview.explicit", |client, _case| {
            client.musician_data_overview()
        })
        .await;
        check_passthrough("musician_data_overview.defaults", |client, _case| {
            client.musician_data_overview()
        })
        .await;
        check_passthrough("musician_play_trend.explicit", |client, case| {
            client
                .musician_play_trend()
                .start_time(case.text("startTime"))
                .end_time(case.text("endTime"))
        })
        .await;
        check_passthrough("musician_play_trend.defaults", |client, case| {
            client
                .musician_play_trend()
                .start_time(case.text("startTime"))
                .end_time(case.text("endTime"))
        })
        .await;
        check_passthrough("musician_tasks.explicit", |client, _case| {
            client.musician_tasks()
        })
        .await;
        check_passthrough("musician_tasks.defaults", |client, _case| {
            client.musician_tasks()
        })
        .await;
        check_passthrough("musician_tasks_new.explicit", |client, _case| {
            client.musician_tasks_new()
        })
        .await;
        check_passthrough("musician_tasks_new.defaults", |client, _case| {
            client.musician_tasks_new()
        })
        .await;
        check_passthrough("musician_vip_tasks.explicit", |client, _case| {
            client.musician_vip_tasks()
        })
        .await;
        check_passthrough("musician_vip_tasks.defaults", |client, _case| {
            client.musician_vip_tasks()
        })
        .await;
    }
    #[cfg(feature = "api-mv")]
    {
        check_passthrough("mv_detail.explicit", |client, case| {
            client.mv_detail().mvid(case.text("mvid").parse().unwrap())
        })
        .await;
        check_passthrough("mv_detail.defaults", |client, case| {
            client.mv_detail().mvid(case.text("mvid").parse().unwrap())
        })
        .await;
        check_passthrough("mv_exclusive_rcmd.explicit", |client, case| {
            client
                .mv_exclusive_rcmd()
                .offset(case.text("offset").parse().unwrap())
                .limit(case.text("limit").parse().unwrap())
        })
        .await;
        check_passthrough("mv_exclusive_rcmd.defaults", |client, _case| {
            client.mv_exclusive_rcmd()
        })
        .await;
        check_passthrough("mv_first.explicit", |client, case| {
            client
                .mv_first()
                .area(case.text("area"))
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("mv_first.defaults", |client, _case| client.mv_first()).await;
        check_passthrough("mv_sublist.explicit", |client, case| {
            client
                .mv_sublist()
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("mv_sublist.defaults", |client, _case| client.mv_sublist()).await;
        check_passthrough("mv_url.explicit", |client, case| {
            client
                .mv_url()
                .mv_id(case.text("id").parse().unwrap())
                .r(case.query["r"].as_u64().unwrap())
        })
        .await;
        check_passthrough("mv_url.defaults", |client, case| {
            client.mv_url().mv_id(case.text("id").parse().unwrap())
        })
        .await;
    }
    #[cfg(feature = "api-nickname")]
    {
        check_passthrough("nickname_check.explicit", |client, case| {
            client.nickname_check().nickname(case.text("nickname"))
        })
        .await;
        check_passthrough("nickname_check.defaults", |client, case| {
            client.nickname_check().nickname(case.text("nickname"))
        })
        .await;
    }
    #[cfg(feature = "api-personal")]
    {
        check_passthrough("personal_fm.explicit", |client, _case| client.personal_fm()).await;
        check_passthrough("personal_fm.defaults", |client, _case| client.personal_fm()).await;
        check_passthrough("personal_fm_mode.explicit", |client, case| {
            client
                .personal_fm_mode()
                .mode(case.text("mode"))
                .submode(case.text("submode"))
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("personal_fm_mode.defaults", |client, case| {
            client
                .personal_fm_mode()
                .mode(case.text("mode"))
                .submode(case.text("submode"))
        })
        .await;
    }
    #[cfg(feature = "api-personalized")]
    {
        check_passthrough("personalized.explicit", |client, case| {
            client
                .personalized_get()
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("personalized.defaults", |client, _case| {
            client.personalized_get()
        })
        .await;
        check_passthrough("personalized_djprogram.explicit", |client, _case| {
            client.personalized_djprogram()
        })
        .await;
        check_passthrough("personalized_djprogram.defaults", |client, _case| {
            client.personalized_djprogram()
        })
        .await;
        check_passthrough("personalized_mv.explicit", |client, _case| {
            client.personalized_mv()
        })
        .await;
        check_passthrough("personalized_mv.defaults", |client, _case| {
            client.personalized_mv()
        })
        .await;
        check_passthrough("personalized_newsong.explicit", |client, case| {
            client
                .personalized_newsong()
                .limit(case.query["limit"].as_u64().unwrap())
                .area_id(case.query["areaId"].as_u64().unwrap())
        })
        .await;
        check_passthrough("personalized_newsong.defaults", |client, _case| {
            client.personalized_newsong()
        })
        .await;
        check_passthrough("personalized_privatecontent.explicit", |client, _case| {
            client.personalized_privatecontent()
        })
        .await;
        check_passthrough("personalized_privatecontent.defaults", |client, _case| {
            client.personalized_privatecontent()
        })
        .await;
        check_passthrough(
            "personalized_privatecontent_list.explicit",
            |client, case| {
                client
                    .personalized_privatecontent_list()
                    .offset(case.query["offset"].as_u64().unwrap())
                    .limit(case.query["limit"].as_u64().unwrap())
            },
        )
        .await;
        check_passthrough(
            "personalized_privatecontent_list.defaults",
            |client, _case| client.personalized_privatecontent_list(),
        )
        .await;
    }
    #[cfg(feature = "api-playlist")]
    {
        check_passthrough("pl_count.explicit", |client, _case| client.playlist_count()).await;
        check_passthrough("pl_count.defaults", |client, _case| client.playlist_count()).await;
        check_passthrough("playlist_category_list.explicit", |client, case| {
            client
                .playlist_category_list()
                .cat(case.text("cat"))
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("playlist_category_list.defaults", |client, _case| {
            client.playlist_category_list()
        })
        .await;
        check_passthrough("playlist_detail_dynamic.explicit", |client, case| {
            client
                .playlist_detail_dynamic()
                .playlist_id(case.text("id").parse().unwrap())
                .s(case.query["s"].as_u64().unwrap())
        })
        .await;
        check_passthrough("playlist_detail_dynamic.defaults", |client, case| {
            client
                .playlist_detail_dynamic()
                .playlist_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("playlist_detail_rcmd_get.explicit", |client, case| {
            client
                .playlist_detail_rcmd_get()
                .playlist_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("playlist_detail_rcmd_get.defaults", |client, case| {
            client
                .playlist_detail_rcmd_get()
                .playlist_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("playlist_highquality_tags.explicit", |client, _case| {
            client.playlist_highquality_tags()
        })
        .await;
        check_passthrough("playlist_highquality_tags.defaults", |client, _case| {
            client.playlist_highquality_tags()
        })
        .await;
        check_passthrough("playlist_mylike.explicit", |client, case| {
            client
                .playlist_mylike()
                .time(case.text("time"))
                .limit(case.text("limit").parse().unwrap())
        })
        .await;
        check_passthrough("playlist_mylike.defaults", |client, _case| {
            client.playlist_mylike()
        })
        .await;
        check_passthrough("playlist_subscribers.explicit", |client, case| {
            client
                .playlist_subscribers()
                .playlist_id(case.text("id").parse().unwrap())
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("playlist_subscribers.defaults", |client, case| {
            client
                .playlist_subscribers()
                .playlist_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("playlist_video_recent.explicit", |client, _case| {
            client.playlist_video_recent()
        })
        .await;
        check_passthrough("playlist_video_recent.defaults", |client, _case| {
            client.playlist_video_recent()
        })
        .await;
    }
    #[cfg(feature = "api-playmode")]
    {
        check_passthrough("playmode_song_vector.explicit", |client, case| {
            client.playmode_song_vector().ids(case.text("ids"))
        })
        .await;
        check_passthrough("playmode_song_vector.defaults", |client, case| {
            client.playmode_song_vector().ids(case.text("ids"))
        })
        .await;
    }
    #[cfg(feature = "api-program")]
    {
        check_passthrough("program_recommend.explicit", |client, case| {
            client
                .program_recommend()
                .type_(case.text("type"))
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("program_recommend.defaults", |client, case| {
            client.program_recommend().type_(case.text("type"))
        })
        .await;
    }
    #[cfg(feature = "api-recent")]
    {
        check_passthrough("recent_listen_list.explicit", |client, _case| {
            client.recent_listen_list()
        })
        .await;
        check_passthrough("recent_listen_list.defaults", |client, _case| {
            client.recent_listen_list()
        })
        .await;
    }
    #[cfg(feature = "api-recommend")]
    {
        check_passthrough("recommend_resource.explicit", |client, _case| {
            client.recommend_resource()
        })
        .await;
        check_passthrough("recommend_resource.defaults", |client, _case| {
            client.recommend_resource()
        })
        .await;
        check_passthrough("recommend_songs.explicit", |client, _case| {
            client.recommend_songs()
        })
        .await;
        check_passthrough("recommend_songs.defaults", |client, _case| {
            client.recommend_songs()
        })
        .await;
        check_passthrough("recommend_songs_dislike.explicit", |client, case| {
            client
                .recommend_songs_dislike()
                .id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("recommend_songs_dislike.defaults", |client, case| {
            client
                .recommend_songs_dislike()
                .id(case.text("id").parse().unwrap())
        })
        .await;
    }
    #[cfg(feature = "api-record")]
    {
        check_passthrough("record_recent_album.explicit", |client, case| {
            client
                .record_recent_album()
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("record_recent_album.defaults", |client, _case| {
            client.record_recent_album()
        })
        .await;
        check_passthrough("record_recent_dj.explicit", |client, case| {
            client
                .record_recent_dj()
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("record_recent_dj.defaults", |client, _case| {
            client.record_recent_dj()
        })
        .await;
        check_passthrough("record_recent_playlist.explicit", |client, case| {
            client
                .record_recent_playlist()
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("record_recent_playlist.defaults", |client, _case| {
            client.record_recent_playlist()
        })
        .await;
        check_passthrough("record_recent_song.explicit", |client, case| {
            client
                .record_recent_song()
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("record_recent_song.defaults", |client, _case| {
            client.record_recent_song()
        })
        .await;
        check_passthrough("record_recent_video.explicit", |client, case| {
            client
                .record_recent_video()
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("record_recent_video.defaults", |client, _case| {
            client.record_recent_video()
        })
        .await;
        check_passthrough("record_recent_voice.explicit", |client, case| {
            client
                .record_recent_voice()
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("record_recent_voice.defaults", |client, _case| {
            client.record_recent_voice()
        })
        .await;
    }
    #[cfg(feature = "api-sheet")]
    {
        check_passthrough("sheet_list.explicit", |client, case| {
            client
                .sheet_list()
                .id(case.text("id").parse().unwrap())
                .ab(case.text("ab"))
        })
        .await;
        check_passthrough("sheet_list.defaults", |client, case| {
            client.sheet_list().id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("sheet_preview.explicit", |client, case| {
            client.sheet_preview().id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("sheet_preview.defaults", |client, case| {
            client.sheet_preview().id(case.text("id").parse().unwrap())
        })
        .await;
    }
    #[cfg(feature = "api-simi")]
    {
        check_passthrough("simi_artist.explicit", |client, case| {
            client
                .simi_artist()
                .artist_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("simi_artist.defaults", |client, case| {
            client
                .simi_artist()
                .artist_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("simi_mv.explicit", |client, case| {
            client.simi_mv().mvid(case.text("mvid").parse().unwrap())
        })
        .await;
        check_passthrough("simi_mv.defaults", |client, case| {
            client.simi_mv().mvid(case.text("mvid").parse().unwrap())
        })
        .await;
        check_passthrough("simi_playlist.explicit", |client, case| {
            client
                .simi_playlist()
                .playlist_id(case.text("id").parse().unwrap())
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("simi_playlist.defaults", |client, case| {
            client
                .simi_playlist()
                .playlist_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("simi_song.explicit", |client, case| {
            client
                .simi_song()
                .song_id(case.text("id").parse().unwrap())
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("simi_song.defaults", |client, case| {
            client.simi_song().song_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("simi_user.explicit", |client, case| {
            client
                .simi_user()
                .user_id(case.text("id").parse().unwrap())
                .limit(case.text("limit").parse().unwrap())
                .offset(case.text("offset").parse().unwrap())
        })
        .await;
        check_passthrough("simi_user.defaults", |client, case| {
            client.simi_user().user_id(case.text("id").parse().unwrap())
        })
        .await;
    }
    #[cfg(feature = "api-song")]
    {
        check_passthrough("song_downlist.explicit", |client, case| {
            client
                .song_downlist()
                .limit(case.text("limit").parse().unwrap())
                .offset(case.text("offset").parse().unwrap())
        })
        .await;
        check_passthrough("song_downlist.defaults", |client, _case| {
            client.song_downlist()
        })
        .await;
        check_passthrough("song_monthdownlist.explicit", |client, case| {
            client
                .song_monthdownlist()
                .limit(case.text("limit").parse().unwrap())
                .offset(case.text("offset").parse().unwrap())
        })
        .await;
        check_passthrough("song_monthdownlist.defaults", |client, _case| {
            client.song_monthdownlist()
        })
        .await;
        check_passthrough("song_purchased.explicit", |client, case| {
            client
                .song_purchased()
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("song_purchased.defaults", |client, _case| {
            client.song_purchased()
        })
        .await;
        check_passthrough("song_red_count.explicit", |client, case| {
            client
                .song_red_count()
                .song_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("song_red_count.defaults", |client, case| {
            client
                .song_red_count()
                .song_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("song_singledownlist.explicit", |client, case| {
            client
                .song_singledownlist()
                .limit(case.text("limit").parse().unwrap())
                .offset(case.text("offset").parse().unwrap())
        })
        .await;
        check_passthrough("song_singledownlist.defaults", |client, _case| {
            client.song_singledownlist()
        })
        .await;
    }
    #[cfg(feature = "api-style")]
    {
        check_passthrough("style_album.explicit", |client, case| {
            client
                .style_album()
                .cursor(case.query["cursor"].as_u64().unwrap())
                .size(case.query["size"].as_u64().unwrap())
                .tag_id(case.text("tagId").parse().unwrap())
                .sort(case.query["sort"].as_u64().unwrap())
        })
        .await;
        check_passthrough("style_album.defaults", |client, case| {
            client
                .style_album()
                .tag_id(case.text("tagId").parse().unwrap())
        })
        .await;
        check_passthrough("style_artist.explicit", |client, case| {
            client
                .style_artist()
                .cursor(case.query["cursor"].as_u64().unwrap())
                .size(case.query["size"].as_u64().unwrap())
                .tag_id(case.text("tagId").parse().unwrap())
        })
        .await;
        check_passthrough("style_artist.defaults", |client, case| {
            client
                .style_artist()
                .tag_id(case.text("tagId").parse().unwrap())
        })
        .await;
        check_passthrough("style_detail.explicit", |client, case| {
            client
                .style_detail()
                .tag_id(case.text("tagId").parse().unwrap())
        })
        .await;
        check_passthrough("style_detail.defaults", |client, case| {
            client
                .style_detail()
                .tag_id(case.text("tagId").parse().unwrap())
        })
        .await;
        check_passthrough("style_list.explicit", |client, _case| client.style_list()).await;
        check_passthrough("style_list.defaults", |client, _case| client.style_list()).await;
        check_passthrough("style_playlist.explicit", |client, case| {
            client
                .style_playlist()
                .cursor(case.query["cursor"].as_u64().unwrap())
                .size(case.query["size"].as_u64().unwrap())
                .tag_id(case.text("tagId").parse().unwrap())
        })
        .await;
        check_passthrough("style_playlist.defaults", |client, case| {
            client
                .style_playlist()
                .tag_id(case.text("tagId").parse().unwrap())
        })
        .await;
        check_passthrough("style_preference.explicit", |client, _case| {
            client.style_preference()
        })
        .await;
        check_passthrough("style_preference.defaults", |client, _case| {
            client.style_preference()
        })
        .await;
        check_passthrough("style_song.explicit", |client, case| {
            client
                .style_song()
                .cursor(case.query["cursor"].as_u64().unwrap())
                .size(case.query["size"].as_u64().unwrap())
                .tag_id(case.text("tagId").parse().unwrap())
                .sort(case.query["sort"].as_u64().unwrap())
        })
        .await;
        check_passthrough("style_song.defaults", |client, case| {
            client
                .style_song()
                .tag_id(case.text("tagId").parse().unwrap())
        })
        .await;
    }
    #[cfg(feature = "api-threshold")]
    {
        check_passthrough("threshold_detail_get.explicit", |client, _case| {
            client.threshold_detail_get()
        })
        .await;
        check_passthrough("threshold_detail_get.defaults", |client, _case| {
            client.threshold_detail_get()
        })
        .await;
    }
    #[cfg(feature = "api-top")]
    {
        check_passthrough("top_artists.explicit", |client, case| {
            client
                .top_artists()
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("top_artists.defaults", |client, _case| client.top_artists()).await;
        check_passthrough("top_mv.explicit", |client, case| {
            client
                .top_mv()
                .area(case.text("area"))
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("top_mv.defaults", |client, _case| client.top_mv()).await;
        check_passthrough("top_playlist_highquality.explicit", |client, case| {
            client
                .top_playlist_highquality()
                .cat(case.text("cat"))
                .limit(case.query["limit"].as_u64().unwrap())
                .before(case.query["before"].as_u64().unwrap())
        })
        .await;
        check_passthrough("top_playlist_highquality.defaults", |client, _case| {
            client.top_playlist_highquality()
        })
        .await;
        check_passthrough("top_song.explicit", |client, case| {
            client
                .top_song()
                .type_(case.query["type"].as_u64().unwrap())
        })
        .await;
        check_passthrough("top_song.defaults", |client, _case| client.top_song()).await;
    }
    #[cfg(feature = "api-topic")]
    {
        check_passthrough("topic_detail.explicit", |client, case| {
            client
                .topic_detail()
                .actid(case.text("actid").parse().unwrap())
        })
        .await;
        check_passthrough("topic_detail.defaults", |client, case| {
            client
                .topic_detail()
                .actid(case.text("actid").parse().unwrap())
        })
        .await;
        check_passthrough("topic_detail_event_hot.explicit", |client, case| {
            client
                .topic_detail_event_hot()
                .actid(case.text("actid").parse().unwrap())
        })
        .await;
        check_passthrough("topic_detail_event_hot.defaults", |client, case| {
            client
                .topic_detail_event_hot()
                .actid(case.text("actid").parse().unwrap())
        })
        .await;
        check_passthrough("topic_sublist.explicit", |client, case| {
            client
                .topic_sublist()
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("topic_sublist.defaults", |client, _case| {
            client.topic_sublist()
        })
        .await;
    }
    #[cfg(feature = "api-toplist")]
    {
        check_passthrough("toplist.explicit", |client, _case| client.toplist_get()).await;
        check_passthrough("toplist.defaults", |client, _case| client.toplist_get()).await;
        check_passthrough("toplist_detail.explicit", |client, _case| {
            client.toplist_detail()
        })
        .await;
        check_passthrough("toplist_detail.defaults", |client, _case| {
            client.toplist_detail()
        })
        .await;
        check_passthrough("toplist_detail_v2.explicit", |client, _case| {
            client.toplist_detail_v2()
        })
        .await;
        check_passthrough("toplist_detail_v2.defaults", |client, _case| {
            client.toplist_detail_v2()
        })
        .await;
    }
    #[cfg(feature = "api-ugc")]
    {
        check_passthrough("ugc_album_get.explicit", |client, case| {
            client
                .ugc_album_get()
                .album_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("ugc_album_get.defaults", |client, case| {
            client
                .ugc_album_get()
                .album_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("ugc_artist_get.explicit", |client, case| {
            client
                .ugc_artist_get()
                .artist_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("ugc_artist_get.defaults", |client, case| {
            client
                .ugc_artist_get()
                .artist_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("ugc_artist_search.explicit", |client, case| {
            client
                .ugc_artist_search()
                .keyword(case.text("keyword"))
                .limit(case.text("limit").parse().unwrap())
        })
        .await;
        check_passthrough("ugc_artist_search.defaults", |client, case| {
            client.ugc_artist_search().keyword(case.text("keyword"))
        })
        .await;
        check_passthrough("ugc_detail.explicit", |client, case| {
            client
                .ugc_detail()
                .audit_status(case.text("auditStatus"))
                .limit(case.text("limit").parse().unwrap())
                .offset(case.text("offset").parse().unwrap())
                .order(case.text("order"))
                .sort_by(case.text("sortBy"))
                .type_(case.query["type"].clone())
        })
        .await;
        check_passthrough("ugc_detail.defaults", |client, _case| client.ugc_detail()).await;
        check_passthrough("ugc_mv_get.explicit", |client, case| {
            client.ugc_mv_get().mv_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("ugc_mv_get.defaults", |client, case| {
            client.ugc_mv_get().mv_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("ugc_song_get.explicit", |client, case| {
            client
                .ugc_song_get()
                .song_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("ugc_song_get.defaults", |client, case| {
            client
                .ugc_song_get()
                .song_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("ugc_user_devote.explicit", |client, _case| {
            client.ugc_user_devote()
        })
        .await;
        check_passthrough("ugc_user_devote.defaults", |client, _case| {
            client.ugc_user_devote()
        })
        .await;
    }
    #[cfg(feature = "api-user")]
    {
        check_passthrough("get_userids.explicit", |client, case| {
            client.user_get_ids().nicknames(case.text("nicknames"))
        })
        .await;
        check_passthrough("get_userids.defaults", |client, case| {
            client.user_get_ids().nicknames(case.text("nicknames"))
        })
        .await;
        check_passthrough("likelist.explicit", |client, case| {
            client
                .user_like_list()
                .user_id(case.text("uid").parse().unwrap())
        })
        .await;
        check_passthrough("likelist.defaults", |client, case| {
            client
                .user_like_list()
                .user_id(case.text("uid").parse().unwrap())
        })
        .await;
        check_passthrough("setting.explicit", |client, _case| client.user_setting()).await;
        check_passthrough("setting.defaults", |client, _case| client.user_setting()).await;
        check_passthrough("user_audio.explicit", |client, case| {
            client
                .user_audio()
                .user_id(case.text("uid").parse().unwrap())
        })
        .await;
        check_passthrough("user_audio.defaults", |client, case| {
            client
                .user_audio()
                .user_id(case.text("uid").parse().unwrap())
        })
        .await;
        check_passthrough("user_cloud.explicit", |client, case| {
            client
                .user_cloud()
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("user_cloud.defaults", |client, _case| client.user_cloud()).await;
        check_passthrough("user_comment_history.explicit", |client, case| {
            client
                .user_comment_history()
                .limit(case.text("limit").parse().unwrap())
                .user_id(case.text("uid").parse().unwrap())
                .time(case.text("time").parse().unwrap())
        })
        .await;
        check_passthrough("user_comment_history.defaults", |client, case| {
            client
                .user_comment_history()
                .user_id(case.text("uid").parse().unwrap())
        })
        .await;
        check_passthrough("user_medal.explicit", |client, case| {
            client
                .user_medal()
                .user_id(case.text("uid").parse().unwrap())
        })
        .await;
        check_passthrough("user_medal.defaults", |client, case| {
            client
                .user_medal()
                .user_id(case.text("uid").parse().unwrap())
        })
        .await;
        check_passthrough("user_mutualfollow_get.explicit", |client, case| {
            client
                .user_mutualfollow_get()
                .user_id(case.text("uid").parse().unwrap())
        })
        .await;
        check_passthrough("user_mutualfollow_get.defaults", |client, case| {
            client
                .user_mutualfollow_get()
                .user_id(case.text("uid").parse().unwrap())
        })
        .await;
        check_passthrough("user_playlist.explicit", |client, case| {
            client
                .user_playlist()
                .user_id(case.text("uid").parse().unwrap())
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("user_playlist.defaults", |client, case| {
            client
                .user_playlist()
                .user_id(case.text("uid").parse().unwrap())
        })
        .await;
        check_passthrough("user_replacephone.explicit", |client, case| {
            client
                .user_replacephone()
                .phone(case.text("phone"))
                .captcha(case.text("captcha"))
                .oldcaptcha(case.text("oldcaptcha"))
                .countrycode(case.text("countrycode"))
        })
        .await;
        check_passthrough("user_replacephone.defaults", |client, case| {
            client
                .user_replacephone()
                .phone(case.text("phone"))
                .captcha(case.text("captcha"))
                .oldcaptcha(case.text("oldcaptcha"))
        })
        .await;
        check_passthrough("user_social_status.explicit", |client, case| {
            client
                .user_social_status()
                .user_id(case.text("uid").parse().unwrap())
        })
        .await;
        check_passthrough("user_social_status.defaults", |client, case| {
            client
                .user_social_status()
                .user_id(case.text("uid").parse().unwrap())
        })
        .await;
        check_passthrough("user_social_status_rcmd.explicit", |client, _case| {
            client.user_social_status_rcmd()
        })
        .await;
        check_passthrough("user_social_status_rcmd.defaults", |client, _case| {
            client.user_social_status_rcmd()
        })
        .await;
        check_passthrough("user_social_status_support.explicit", |client, _case| {
            client.user_social_status_support()
        })
        .await;
        check_passthrough("user_social_status_support.defaults", |client, _case| {
            client.user_social_status_support()
        })
        .await;
        check_passthrough("user_subcount.explicit", |client, _case| {
            client.user_subcount()
        })
        .await;
        check_passthrough("user_subcount.defaults", |client, _case| {
            client.user_subcount()
        })
        .await;
    }
    #[cfg(feature = "api-video")]
    {
        check_passthrough("video_category_list.explicit", |client, case| {
            client
                .video_category_list()
                .offset(case.query["offset"].as_u64().unwrap())
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("video_category_list.defaults", |client, _case| {
            client.video_category_list()
        })
        .await;
        check_passthrough("video_detail.explicit", |client, case| {
            client
                .video_detail()
                .video_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("video_detail.defaults", |client, case| {
            client
                .video_detail()
                .video_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("video_group.explicit", |client, case| {
            client
                .video_group()
                .video_id(case.text("id").parse().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("video_group.defaults", |client, case| {
            client
                .video_group()
                .video_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("video_group_list.explicit", |client, _case| {
            client.video_group_list()
        })
        .await;
        check_passthrough("video_group_list.defaults", |client, _case| {
            client.video_group_list()
        })
        .await;
        check_passthrough("video_timeline_all.explicit", |client, case| {
            client
                .video_timeline_all()
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("video_timeline_all.defaults", |client, _case| {
            client.video_timeline_all()
        })
        .await;
        check_passthrough("video_timeline_recommend.explicit", |client, case| {
            client
                .video_timeline_recommend()
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("video_timeline_recommend.defaults", |client, _case| {
            client.video_timeline_recommend()
        })
        .await;
    }
    #[cfg(feature = "api-vip")]
    {
        check_passthrough("vip_growthpoint.explicit", |client, _case| {
            client.vip_growthpoint()
        })
        .await;
        check_passthrough("vip_growthpoint.defaults", |client, _case| {
            client.vip_growthpoint()
        })
        .await;
        check_passthrough("vip_growthpoint_details.explicit", |client, case| {
            client
                .vip_growthpoint_details()
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("vip_growthpoint_details.defaults", |client, _case| {
            client.vip_growthpoint_details()
        })
        .await;
        check_passthrough("vip_growthpoint_get.explicit", |client, case| {
            client.vip_growthpoint_get().ids(case.text("ids"))
        })
        .await;
        check_passthrough("vip_growthpoint_get.defaults", |client, case| {
            client.vip_growthpoint_get().ids(case.text("ids"))
        })
        .await;
        check_passthrough("vip_info.explicit", |client, case| {
            client.vip_info().user_id(case.text("uid").parse().unwrap())
        })
        .await;
        check_passthrough("vip_info.defaults", |client, case| {
            client.vip_info().user_id(case.text("uid").parse().unwrap())
        })
        .await;
        check_passthrough("vip_info_v2.explicit", |client, case| {
            client
                .vip_info_v2()
                .user_id(case.text("uid").parse().unwrap())
        })
        .await;
        check_passthrough("vip_info_v2.defaults", |client, case| {
            client
                .vip_info_v2()
                .user_id(case.text("uid").parse().unwrap())
        })
        .await;
        check_passthrough("vip_tasks.explicit", |client, _case| client.vip_tasks()).await;
        check_passthrough("vip_tasks.defaults", |client, _case| client.vip_tasks()).await;
    }
    #[cfg(feature = "api-voice")]
    {
        check_passthrough("voice_detail.explicit", |client, case| {
            client
                .voice_detail()
                .voice_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("voice_detail.defaults", |client, case| {
            client
                .voice_detail()
                .voice_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("voice_lyric.explicit", |client, case| {
            client
                .voice_lyric()
                .voice_id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("voice_lyric.defaults", |client, case| {
            client
                .voice_lyric()
                .voice_id(case.text("id").parse().unwrap())
        })
        .await;
    }
    #[cfg(feature = "api-voicelist")]
    {
        check_passthrough("voicelist_detail.explicit", |client, case| {
            client
                .voicelist_detail()
                .id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("voicelist_detail.defaults", |client, case| {
            client
                .voicelist_detail()
                .id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("voicelist_list.explicit", |client, case| {
            client
                .voicelist_list()
                .limit(case.text("limit").parse().unwrap())
                .offset(case.text("offset").parse().unwrap())
                .voice_list_id(case.text("voiceListId").parse().unwrap())
        })
        .await;
        check_passthrough("voicelist_list.defaults", |client, case| {
            client
                .voicelist_list()
                .voice_list_id(case.text("voiceListId").parse().unwrap())
        })
        .await;
        check_passthrough("voicelist_my_created.explicit", |client, case| {
            client
                .voicelist_my_created()
                .limit(case.query["limit"].as_u64().unwrap())
        })
        .await;
        check_passthrough("voicelist_my_created.defaults", |client, _case| {
            client.voicelist_my_created()
        })
        .await;
        check_passthrough("voicelist_search.explicit", |client, case| {
            client
                .voicelist_search()
                .keyword(case.text("keyword"))
                .limit(case.text("limit").parse().unwrap())
                .offset(case.text("offset").parse().unwrap())
        })
        .await;
        check_passthrough("voicelist_search.defaults", |client, _case| {
            client.voicelist_search()
        })
        .await;
    }
    #[cfg(feature = "api-yunbei")]
    {
        check_passthrough("yunbei.explicit", |client, _case| client.yunbei_get()).await;
        check_passthrough("yunbei.defaults", |client, _case| client.yunbei_get()).await;
        check_passthrough("yunbei_expense.explicit", |client, case| {
            client
                .yunbei_expense()
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("yunbei_expense.defaults", |client, _case| {
            client.yunbei_expense()
        })
        .await;
        check_passthrough("yunbei_info.explicit", |client, _case| client.yunbei_info()).await;
        check_passthrough("yunbei_info.defaults", |client, _case| client.yunbei_info()).await;
        check_passthrough("yunbei_rcmd_song.explicit", |client, case| {
            client
                .yunbei_rcmd_song()
                .id(case.text("id").parse().unwrap())
                .reason(case.text("reason"))
                .yunbei_num(case.query["yunbeiNum"].as_u64().unwrap())
        })
        .await;
        check_passthrough("yunbei_rcmd_song.defaults", |client, case| {
            client
                .yunbei_rcmd_song()
                .id(case.text("id").parse().unwrap())
        })
        .await;
        check_passthrough("yunbei_receipt.explicit", |client, case| {
            client
                .yunbei_receipt()
                .limit(case.query["limit"].as_u64().unwrap())
                .offset(case.query["offset"].as_u64().unwrap())
        })
        .await;
        check_passthrough("yunbei_receipt.defaults", |client, _case| {
            client.yunbei_receipt()
        })
        .await;
        check_passthrough("yunbei_task_finish.explicit", |client, case| {
            client
                .yunbei_task_finish()
                .user_task_id(case.text("userTaskId").parse().unwrap())
                .deposit_code(case.text("depositCode"))
        })
        .await;
        check_passthrough("yunbei_task_finish.defaults", |client, case| {
            client
                .yunbei_task_finish()
                .user_task_id(case.text("userTaskId").parse().unwrap())
        })
        .await;
        check_passthrough("yunbei_tasks.explicit", |client, _case| {
            client.yunbei_tasks()
        })
        .await;
        check_passthrough("yunbei_tasks.defaults", |client, _case| {
            client.yunbei_tasks()
        })
        .await;
        check_passthrough("yunbei_tasks_todo.explicit", |client, _case| {
            client.yunbei_tasks_todo()
        })
        .await;
        check_passthrough("yunbei_tasks_todo.defaults", |client, _case| {
            client.yunbei_tasks_todo()
        })
        .await;
        check_passthrough("yunbei_today.explicit", |client, _case| {
            client.yunbei_today()
        })
        .await;
        check_passthrough("yunbei_today.defaults", |client, _case| {
            client.yunbei_today()
        })
        .await;
    }
}

#[cfg(feature = "api-ugc")]
#[test]
fn ugc_detail_uses_javascript_falsy_defaults_for_json_type() {
    let case = &FIXTURES.cases["ugc_detail.defaults"];
    let (client, _) = replay(case, case.params());

    for value in [json!(0), json!(false), Value::Null, json!("")] {
        let spec = client.ugc_detail().type_(value).prepare().unwrap();
        assert_eq!(spec.params["type"], json!(1));
    }

    let spec = client.ugc_detail().type_(json!("0")).prepare().unwrap();
    assert_eq!(spec.params["type"], json!("0"));
}
