use ncm_api::prelude::{RequestBuilder, SongDownloadUrlSetters};
use ncm_api::{Client, Level};
use ncm_core::Error;

/// Resolve a download URL for one track.
///
/// # Errors
///
/// Returns [`Error::Decode`] if the upstream omits the URL.
pub async fn download_url(
    client: &Client,
    song_id: u64,
    level: Level,
    unblock: Option<bool>,
) -> Result<String, Error> {
    let mut builder = client.song_download_url().song_id(song_id).level(level);
    if let Some(unblock) = unblock {
        builder = builder.unblock(unblock);
    }

    builder.execute().await?.into_result()?.url.ok_or_else(|| {
        Error::Decode(
            "song/download/url: upstream returned no url (trial/region/fee restriction)".into(),
        )
    })
}
