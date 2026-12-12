//! Compare generated calls with the arguments received by api-enhanced's request function.
//! Regenerate the committed captures with `node tests/record_api_enhanced.mjs <upstream-clone>`.

#![cfg(any(
    feature = "api-device",
    feature = "api-playback",
    feature = "api-song",
    feature = "api-playlist",
    feature = "api-user",
    feature = "api-search",
    feature = "api-comment",
    feature = "api-register"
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
        feature = "api-device",
        feature = "api-song",
        feature = "api-playlist",
        feature = "api-search",
        feature = "api-comment"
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
    feature = "api-device",
    feature = "api-song",
    feature = "api-playback",
    feature = "api-playlist",
    feature = "api-user",
    feature = "api-search",
    feature = "api-comment"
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
    assert_eq!(spec.path, capture.path.as_str());
    let Some(EnvelopeRef::Id(envelope)) = spec.envelope else {
        panic!("expected a built-in envelope for {}", spec.label);
    };
    assert_eq!(envelope.as_str(), capture.envelope);
    assert_eq!(spec.anti_cheat.as_str(), capture.anti_cheat);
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
    feature = "api-device",
    feature = "api-song",
    feature = "api-playback",
    feature = "api-playlist",
    feature = "api-user",
    feature = "api-search",
    feature = "api-comment"
))]
async fn check_passthrough<B: RequestBuilder + Send>(
    name: &str,
    build: impl FnOnce(&Client, &Case) -> B,
) {
    let case = &FIXTURES.cases[name];
    let (client, mut session) = replay(case, case.params());
    let builder = build(&client, case);
    compare(case, &builder, Platform::Pc, case.params());
    let response = builder.execute(&mut session).await.unwrap();
    let mut expected = case.passthrough_body().as_object().unwrap().clone();
    assert_eq!(json!(response.code), expected.remove("code").unwrap());
    let expected_payload = expected
        .remove("data")
        .or_else(|| expected.remove("result"))
        .unwrap_or(Value::Object(expected));
    // The fixture body must decode into the endpoint's response type. Typed
    // responses also cover the real payload, so equality with the raw JSON is
    // only asserted for endpoints that still return `Value`.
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
                    .period(ncm_api::ListeningPeriod::from_wire(&period.to_string()).unwrap());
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
async fn song_url_id_encoding_bitrate_and_result_order() {
    for name in ["song_url", "song_url.explicit"] {
        let case = &FIXTURES.cases[name];
        let expected = case.params_with(json!({"ids": "[\"9\",\"4\"]"}), json!({"id": "9,4"}));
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
        assert_eq!(rust_ids, [4, 9]);
    }
}

#[cfg(feature = "api-song")]
#[tokio::test]
async fn song_url_v1_level_defaults_and_provider_branch() {
    let case = &FIXTURES.cases["song_url_v1.sky"];
    let expected = case.params_with(json!({"immerseType": "c51"}), json!({"unblock": "false"}));
    let (client, mut session) = replay(case, &expected);
    let builder = client
        .song_url_v1()
        .ids(case.ids())
        .level(case.level())
        .unblock(case.text("unblock").parse().unwrap());
    compare(case, &builder, Platform::Android, &expected);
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
    let expected = case.params_with(json!({"encodeType": "mp3"}), json!({"encodeType": "flac"}));
    compare(case, &builder, Platform::Android, &expected);

    let case = &FIXTURES.cases["song_url_v1.unblock"];
    assert!(case.request.is_none());
    let returned = &case.returned.as_ref().unwrap()["body"]["data"][0];
    assert_eq!(returned["url"], "https://media.invalid/fixture");
    let spec = client
        .song_url_v1()
        .ids(case.ids())
        .level(case.level())
        .unblock(case.text("unblock").parse().unwrap())
        .prepare()
        .unwrap();
    assert_eq!(spec.path, "/api/song/enhance/player/url/v1");
    assert_eq!(
        json!(spec.params),
        json!({"ids":"[9]", "level":"standard", "encodeType":"flac", "unblock":"true"})
    );
}

#[cfg(feature = "api-song")]
#[tokio::test]
async fn download_url_v1_immersion_and_profile() {
    let case = &FIXTURES.cases["song_download_url_v1"];
    let expected = case.params_with(json!({"immerseType": "c51"}), json!({}));
    let (client, mut session) = replay(case, &expected);
    let builder = client
        .song_download_url()
        .song_id(case.song_id())
        .level(case.level());
    compare(case, &builder, Platform::Pc, &expected);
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
        client
            .playlist_detail()
            .playlist_id(case.text("id").parse().unwrap())
            .client_version(case.query["s"].as_u64().unwrap())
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
        let (client, mut session) = replay(case, case.params());
        let builder = client
            .comment_add()
            .resource_id(case.text("id").parse().unwrap())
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
    let expected = base64.params_with(
        json!({"username": "MDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMCBuMzhCNisreDFKeUU4REwvbVErWjNRPT0="}),
        json!({"username": "MDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMCBuMzhCNi0teDFKeUU4RExfbVEtWjNRPT0="}),
    );
    for (case, expected) in [(default, default.params()), (base64, &expected)] {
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
