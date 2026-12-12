use ncm_api::prelude::{ApiResponse, RequestBuilder};
use ncm_api::{Client, Level, SongUrlItem};
use ncm_core::{Error, RequestSession, Session, SessionStore};
use std::ops::ControlFlow;

/// Resolve a download URL for one track.
///
/// The `unblock` argument is retained for source compatibility and is ignored,
/// matching the upstream download endpoint.
///
/// # Errors
///
/// Returns [`Error::Decode`] if the upstream omits the URL.
pub async fn download_url(
    client: &Client,
    session: &mut Session,
    song_id: u64,
    level: Level,
    _unblock: Option<bool>,
) -> Result<String, Error> {
    let response = download_request(client, session.into(), song_id, level).await?;
    require_url(response)
}

/// Resolve a download URL through a shared session store.
///
/// The `unblock` argument is retained for source compatibility and is ignored,
/// matching the upstream download endpoint.
///
/// # Errors
///
/// Returns [`Error::Decode`] if the upstream omits the URL and
/// [`Error::SessionChanged`] if the request's session is replaced in flight.
pub async fn download_url_store(
    client: &Client,
    store: &SessionStore,
    song_id: u64,
    level: Level,
    _unblock: Option<bool>,
) -> Result<String, Error> {
    let response = download_request(client, store.into(), song_id, level).await?;
    require_url(response)
}

async fn download_request<'a>(
    client: &Client,
    session: RequestSession<'a>,
    song_id: u64,
    level: Level,
) -> Result<ApiResponse<SongUrlItem>, Error> {
    let builder = client.song_download_url().song_id(song_id).level(level);
    let handle = client.handle();

    handle
        .send_with_session(
            session,
            move |_| Ok(ControlFlow::Continue(builder.prepare()?)),
            |_, response, _| response.into_api_response("song.download.url"),
        )
        .await
}

fn require_url(response: ApiResponse<SongUrlItem>) -> Result<String, Error> {
    response.into_result()?.url.ok_or_else(|| {
        Error::Decode(
            "song/download/url: upstream returned no url (trial/region/fee restriction)".into(),
        )
    })
}
