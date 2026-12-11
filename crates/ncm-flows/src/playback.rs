use std::ops::ControlFlow;

use ncm_api::Client;
use ncm_api::prelude::RequestBuilder;
use ncm_core::{CallSpec, Error, RequestSession};
use serde::Serialize;
use serde_json::Value;

mod desktop_log;
mod upload;

pub use upload::{ScrobbleUploadReceipt, ScrobbleV1Args, ScrobbleV1Receipt, scrobble_v1};

/// Upstream JSON bodies for the two accepted playback events.
#[derive(Debug)]
pub struct ScrobbleReceipt {
    pub startplay: Value,
    pub play: Value,
}

#[derive(Debug, thiserror::Error)]
pub enum ScrobbleCause {
    #[error(transparent)]
    Request(#[from] Error),
    #[error("HTTP status {0}")]
    Http(u16),
    #[error("the upload response did not acknowledge {0}")]
    MissingFile(String),
}

/// The failed stage and any upstream responses available to the caller.
#[derive(Debug, thiserror::Error)]
#[error("scrobble {stage}: {source}")]
pub struct ScrobbleError {
    /// The event name supplied to the playback service.
    pub stage: &'static str,
    /// The accepted first response if the second stage failed.
    pub first_response: Option<Box<Value>>,
    /// The acknowledged PLV file name if PLD failed.
    pub first_file_name: Option<String>,
    /// The failed stage's response body, if it decoded as JSON.
    pub response: Option<Box<Value>>,
    #[source]
    pub source: ScrobbleCause,
}

impl ScrobbleError {
    fn failed(stage: &'static str, source: ScrobbleCause, response: Option<Value>) -> Self {
        Self {
            stage,
            first_response: None,
            first_file_name: None,
            response: response.map(Box::new),
            source,
        }
    }

    fn after(mut self, response: Value, file_name: Option<String>) -> Self {
        self.first_response = Some(Box::new(response));
        self.first_file_name = file_name;
        self
    }
}

#[derive(Serialize)]
struct Log<T> {
    action: &'static str,
    json: T,
}

// The field order matches the JSON string consumed by the weblog endpoint.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StartPlay<'a> {
    id: &'a str,
    #[serde(rename = "type")]
    kind: &'static str,
    mainsite: &'static str,
    mainsite_web: &'static str,
    content: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Play<'a> {
    download: u8,
    end: &'static str,
    id: &'a str,
    source_id: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    time: Option<&'a str>,
    #[serde(rename = "type")]
    kind: &'static str,
    wifi: u8,
    source: &'static str,
    mainsite: &'static str,
    mainsite_web: &'static str,
    content: &'a str,
}

/// Report one actual playback as consecutive `startplay` and `play` events.
///
/// Pass an exclusive session or a shared session store. IDs and elapsed seconds
/// use their HTTP query text verbatim. `None` omits the duration from `play`.
///
/// # Errors
///
/// Stops at the first failed stage or identity change. A transport error or
/// cancellation can leave an already sent event accepted by the server.
/// Replaying the operation can record an event twice.
pub async fn scrobble<'a>(
    client: &Client,
    session: impl Into<RequestSession<'a>> + Send,
    song_id: &str,
    source_id: &str,
    time: Option<&str>,
) -> Result<ScrobbleReceipt, ScrobbleError> {
    let mut session = session.into();
    let started_at = client.now_ms();
    let content = format!("id={source_id}");
    let startplay = send_log(
        client,
        &mut session,
        started_at,
        Log {
            action: "startplay",
            json: StartPlay {
                id: song_id,
                kind: "song",
                mainsite: "1",
                mainsite_web: "1",
                content: &content,
            },
        },
    )
    .await?;
    let play = send_log(
        client,
        &mut session,
        started_at,
        Log {
            action: "play",
            json: Play {
                download: 0,
                end: "playend",
                id: song_id,
                source_id,
                time,
                kind: "song",
                wifi: 0,
                source: "list",
                mainsite: "1",
                mainsite_web: "1",
                content: &content,
            },
        },
    )
    .await;
    match play {
        Ok(play) => Ok(ScrobbleReceipt { startplay, play }),
        Err(error) => Err(error.after(startplay, None)),
    }
}

async fn send_log(
    client: &Client,
    session: &mut RequestSession<'_>,
    started_at: u64,
    log: Log<impl Serialize + Send>,
) -> Result<Value, ScrobbleError> {
    let stage = log.action;
    let spec = serde_json::to_string(&[log])
        .map_err(Error::from)
        .and_then(|logs| client.playback_weblog().logs(logs).prepare());
    send_step(client, session, started_at, stage, spec).await
}

async fn send_step(
    client: &Client,
    session: &mut RequestSession<'_>,
    started_at: u64,
    stage: &'static str,
    spec: Result<CallSpec, Error>,
) -> Result<Value, ScrobbleError> {
    let request_failed = |error| ScrobbleError::failed(stage, ScrobbleCause::Request(error), None);
    let session = session
        .next(started_at, client.now_ms())
        .map_err(request_failed)?;
    let response = client
        .handle()
        .send_with_session(
            session,
            |_| spec.map(ControlFlow::Continue),
            |_, response, _| Ok(response),
        )
        .await
        .map_err(request_failed)?;
    if !response.status.is_success() {
        return Err(ScrobbleError::failed(
            stage,
            ScrobbleCause::Http(response.status.as_u16()),
            response.json,
        ));
    }
    let body = response
        .json
        .clone()
        .ok_or_else(|| request_failed(Error::Decode("missing playback response body".into())))?;
    match response
        .into_api_response::<Value>(stage)
        .and_then(|reply| reply.check_code())
    {
        Ok(()) => Ok(body),
        Err(error) => Err(ScrobbleError::failed(stage, error.into(), Some(body))),
    }
}
