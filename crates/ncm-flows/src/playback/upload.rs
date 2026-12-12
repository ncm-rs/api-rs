use ncm_api::Client;
use ncm_api::prelude::RequestBuilder;
use ncm_core::{CallSpec, Error, RequestSession};
use serde_json::{Map, Value};

use super::desktop_log::DesktopLog;
use super::{ScrobbleCause, ScrobbleError, send_step};

/// Observations for one completed playback in the host player.
#[derive(Debug, Clone)]
pub struct ScrobbleV1Args {
    pub song_id: u64,
    pub played_seconds: f64,
    pub total_seconds: Option<f64>,
    pub source_id: Option<String>,
    pub source: Option<String>,
    /// Audio bitrate in kbit/s.
    pub bitrate: Option<u32>,
    pub level: Option<String>,
    /// Additional fields actually observed at playback start.
    pub plv_context: Option<Map<String, Value>>,
    /// Additional fields actually observed at playback end.
    pub pld_context: Option<Map<String, Value>>,
}

impl ScrobbleV1Args {
    /// Create playback arguments from a track ID and its observed playing time.
    pub fn new(song_id: u64, played_seconds: f64) -> Self {
        Self {
            song_id,
            played_seconds,
            total_seconds: None,
            source_id: None,
            source: None,
            bitrate: None,
            level: None,
            plv_context: None,
            pld_context: None,
        }
    }
}

/// The file name acknowledged by an upload and its full upstream JSON response.
#[derive(Debug)]
pub struct ScrobbleUploadReceipt {
    pub file_name: String,
    pub response: Value,
}

/// The receipts for both files belonging to one desktop playback.
#[derive(Debug)]
pub struct ScrobbleV1Receipt {
    pub plv: ScrobbleUploadReceipt,
    pub pld: ScrobbleUploadReceipt,
}

/// Submit a completed playback's start and end records using the signed-in session.
///
/// Each upload must acknowledge the exact file name in `data.successfiles`.
/// The caller supplies additional event context observed by its player.
///
/// # Errors
///
/// Invalid inputs and a missing login fail before the first upload. A failure
/// during PLD preserves the accepted PLV receipt. Replaying a sent event can
/// cause duplicate reporting.
pub async fn scrobble_v1<'a>(
    client: &Client,
    session: impl Into<RequestSession<'a>> + Send,
    args: &ScrobbleV1Args,
) -> Result<ScrobbleV1Receipt, ScrobbleError> {
    let mut session = session.into();
    let started_at = client.now_ms();
    let plv_reference_ms = client.now_ms();
    let pld_reference_ms = client.now_ms();
    let mut random_id = [0; 3];
    client.fill_random(&mut random_id);
    let logs = DesktopLog::prepare(
        session.snapshot(),
        started_at,
        plv_reference_ms,
        pld_reference_ms,
        random_id,
        args,
    )
    .map_err(|error| ScrobbleError::failed("PLV", error.into(), None))?;
    let request = |record: &str, file_name: &str| {
        client
            .playback_upload()
            .meta(&logs.meta)
            .cookie(&logs.cookie)
            .app_version(&logs.app_version)
            .record(record)
            .file_name(file_name)
            .prepare()
    };
    let first = file_name(client, None);
    let plv = send_upload(
        client,
        &mut session,
        started_at,
        "PLV",
        request(&logs.plv, &first),
        first,
    )
    .await?;
    let second = file_name(client, Some(&plv.file_name));
    let pld = send_upload(
        client,
        &mut session,
        started_at,
        "PLD",
        request(&logs.pld, &second),
        second,
    )
    .await;
    match pld {
        Ok(pld) => Ok(ScrobbleV1Receipt { plv, pld }),
        Err(error) => Err(error.after(plv.response, Some(plv.file_name))),
    }
}

fn file_name(client: &Client, previous: Option<&str>) -> String {
    let sample = |width: u32| {
        let mut bytes = [0; 4];
        client.fill_random(&mut bytes);
        ((u64::from(u32::from_le_bytes(bytes)) * u64::from(width)) >> 32) as u32
    };
    let prefix = 10_000 + sample(90_000);
    let suffix = 1 + sample(u32::MAX);
    let name = format!("op_{prefix}_0_{suffix}");
    // Distinct names keep the two acknowledgements distinguishable on a collision.
    if previous == Some(name.as_str()) {
        format!("op_{prefix}_0_{}", suffix % u32::MAX + 1)
    } else {
        name
    }
}

async fn send_upload(
    client: &Client,
    session: &mut RequestSession<'_>,
    started_at: u64,
    stage: &'static str,
    spec: Result<CallSpec, Error>,
    file_name: String,
) -> Result<ScrobbleUploadReceipt, ScrobbleError> {
    let response = send_step(client, session, started_at, stage, spec).await?;
    if response["data"]["successfiles"]
        .as_array()
        .is_some_and(|files| files.iter().any(|file| file.as_str() == Some(&file_name)))
    {
        Ok(ScrobbleUploadReceipt {
            file_name,
            response,
        })
    } else {
        Err(ScrobbleError::failed(
            stage,
            ScrobbleCause::MissingFile(file_name),
            Some(response),
        ))
    }
}
