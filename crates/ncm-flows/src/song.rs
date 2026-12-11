use ncm_api::prelude::{ApiResponse, RequestBuilder};
use ncm_api::{Client, Level, SongUrlItem};
use ncm_core::{Error, Session, SessionStore};

/// Resolve a download URL for one track.
///
/// # Errors
///
/// Returns [`Error::Decode`] if the upstream omits the URL.
pub async fn download_url(
    client: &Client,
    session: &mut Session,
    song_id: u64,
    level: Level,
    unblock: Option<bool>,
) -> Result<String, Error> {
    let response = download_request(client, song_id, level, unblock)
        .execute(session)
        .await?;
    require_url(response)
}

/// Resolve a download URL through a shared session store.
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
    unblock: Option<bool>,
) -> Result<String, Error> {
    let response = download_request(client, song_id, level, unblock)
        .execute_store(store)
        .await?;
    require_url(response)
}

fn download_request(
    client: &Client,
    song_id: u64,
    level: Level,
    unblock: Option<bool>,
) -> impl RequestBuilder<Response = SongUrlItem> {
    let mut builder = client.song_download_url().song_id(song_id).level(level);
    if let Some(unblock) = unblock {
        builder = builder.unblock(unblock);
    }
    builder
}

fn require_url(response: ApiResponse<SongUrlItem>) -> Result<String, Error> {
    response.into_result()?.url.ok_or_else(|| {
        Error::Decode(
            "song/download/url: upstream returned no url (trial/region/fee restriction)".into(),
        )
    })
}
