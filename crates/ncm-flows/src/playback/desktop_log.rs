use ncm_core::{Error, Session};
use serde::{Serialize, Serializer};
use serde_json::{Map, Number, Value, json};

use super::ScrobbleV1Args;

pub(super) struct DesktopLog {
    pub(super) meta: String,
    pub(super) cookie: String,
    pub(super) app_version: String,
    pub(super) plv: String,
    pub(super) pld: String,
}

struct Metadata<'a>(&'a [(&'static str, &'a str)]);

impl Serialize for Metadata<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().copied())
    }
}

impl DesktopLog {
    pub(super) fn prepare(
        session: &Session,
        now_ms: u64,
        random_id: [u8; 3],
        args: &ScrobbleV1Args,
    ) -> Result<Self, Error> {
        let song = Song::from_args(args)?;
        let cookie = |key| session.cookie_at(key, now_ms);
        let token = cookie("MUSIC_U").ok_or(Error::AuthRequired { code: 401 })?;
        let version = cookie("appver").unwrap_or("3.1.35");
        let version_code = cookie("versioncode").unwrap_or("205293");
        let full_version = format!("{version}.{version_code}");
        let channel = cookie("channel").unwrap_or("netease");
        let [first, second, third] = random_id;
        let fallback_cid = format!("{first:02x}{second:02x}{third:02x}.{now_ms}.01.0");
        let fields = [
            ("JSESSIONID-WYYY", cookie("JSESSIONID-WYYY").unwrap_or("")),
            ("MUSIC_U", token),
            ("NMTID", session.nmtid_at(now_ms).unwrap_or("")),
            ("WEVNSM", cookie("WEVNSM").unwrap_or("1.0.0")),
            ("WNMCID", cookie("WNMCID").unwrap_or(&fallback_cid)),
            ("__csrf", session.csrf_at(now_ms).unwrap_or("")),
            ("_iuqxldmzr_", "33"),
            ("_ntes_nnid", cookie("_ntes_nnid").unwrap_or(",")),
            ("_ntes_nuid", cookie("_ntes_nuid").unwrap_or("")),
            ("appver", full_version.as_str()),
            ("channel", channel),
            ("clientSign", cookie("clientSign").unwrap_or("")),
            (
                "deviceId",
                cookie("deviceId")
                    .or_else(|| cookie("sDeviceId"))
                    .unwrap_or(&session.device_id),
            ),
            (
                "mode",
                cookie("mode")
                    .or_else(|| cookie("mobilename"))
                    .unwrap_or(""),
            ),
            ("ntes_kaola_ad", "1"),
            ("os", "pc"),
            (
                "osver",
                cookie("osver").unwrap_or("Microsoft-Windows-10-Professional-build-19045-64bit"),
            ),
        ];
        let mut cookie_parts = Vec::with_capacity(fields.len() + 1);
        for (name, value) in fields {
            if value
                .bytes()
                .any(|byte| byte == b';' || byte.is_ascii_control())
            {
                return Err(Error::Build(format!(
                    "invalid desktop log cookie field {name}"
                )));
            }
            cookie_parts.push(format!("{name}={value}"));
            if name == "__csrf" {
                cookie_parts.push("__remember_me=true".into());
            }
        }
        let common = song.fields(channel, cookie("vipType"));
        let mut start = args.plv_context.clone().unwrap_or_default();
        start.extend(common.clone());
        let mut end = args.pld_context.clone().unwrap_or_default();
        end.extend(common);
        end.insert("time".into(), Value::Number(song.played.clone()));
        end.insert("realtime".into(), Value::Number(song.played));
        let plv = record(now_ms, "_plv", &start)?;
        let pld = record(now_ms, "_pld", &end)?;
        Ok(Self {
            meta: serde_json::to_string(&Metadata(&fields))?,
            cookie: cookie_parts.join("; "),
            app_version: version.to_owned(),
            plv,
            pld,
        })
    }
}

struct Song<'a> {
    id: String,
    source_id: String,
    source: &'a str,
    level: &'a str,
    bitrate: u32,
    total: Number,
    played: Number,
}

impl<'a> Song<'a> {
    fn from_args(args: &'a ScrobbleV1Args) -> Result<Self, Error> {
        if args.song_id == 0 {
            return Err(Error::Build("song_id must be positive".into()));
        }
        let played = args.played_seconds;
        if !played.is_finite() || played <= 0.0 {
            return Err(Error::Build(
                "played_seconds must be finite and positive".into(),
            ));
        }
        let total = args.total_seconds.filter(|v| *v != 0.0).unwrap_or(played);
        if !total.is_finite() || total <= 0.0 {
            return Err(Error::Build(
                "total_seconds must be finite and positive".into(),
            ));
        }
        let id = args.song_id.to_string();
        let source_id = args
            .source_id
            .as_deref()
            .filter(|id| !id.is_empty())
            .unwrap_or(&id)
            .to_owned();
        Ok(Self {
            id,
            source_id,
            source: args
                .source
                .as_deref()
                .filter(|s| !s.is_empty())
                .unwrap_or("list"),
            level: args
                .level
                .as_deref()
                .filter(|s| !s.is_empty())
                .unwrap_or("exhigh"),
            bitrate: args.bitrate.filter(|br| *br != 0).unwrap_or(320),
            total: seconds(total),
            played: seconds(played.min(total)),
        })
    }

    fn fields(&self, channel: &str, vip_type: Option<&str>) -> Map<String, Value> {
        let mut fields = Map::from_iter([
            ("id".into(), json!(self.id)),
            ("type".into(), json!("song")),
            ("sourceId".into(), json!(self.source_id)),
            ("source".into(), json!(self.source)),
            ("sourcetype".into(), json!("track")),
            ("resource_time".into(), json!(self.total)),
            ("bitrate".into(), json!(self.bitrate)),
            ("bitrate_level".into(), json!(self.level)),
            ("channel".into(), json!(channel)),
        ]);
        if let Some(vip_type) = vip_type {
            fields.insert("vipType".into(), json!(vip_type));
        }
        fields
    }
}

// JavaScript prints whole seconds without a trailing decimal point.
fn seconds(value: f64) -> Number {
    if value.fract() == 0.0 && value < u64::MAX as f64 {
        Number::from(value as u64)
    } else {
        Number::from_f64(value).expect("validated finite duration")
    }
}

fn record(now_ms: u64, action: &str, fields: &Map<String, Value>) -> Result<String, Error> {
    Ok(format!(
        "{}\u{1}{action}\u{1}{}",
        now_ms / 1000,
        serde_json::to_string(fields)?
    ))
}
