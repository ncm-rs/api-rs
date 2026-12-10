use ncm_api::prelude::{RequestBuilder, SongDownloadUrlSetters};
use ncm_api::{Client, Level};
use ncm_core::Error;

/// Resolve a download URL for one track.
///
/// `None` in the result means the upstream returned no URL, which normally
/// indicates a trial/region/fee restriction rather than a protocol error.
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
