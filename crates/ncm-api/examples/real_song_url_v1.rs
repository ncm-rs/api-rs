//! Real xeapi call, including the `/api/bsr/sk/get` handshake.
//!
//!     cargo run -p ncm-api --example real_song_url_v1 -- 33894312
//!
//! Requires network access. Non-VIP accounts may only receive a trial URL.

use ncm_api::prelude::*;
use ncm_api::{Client, Level};
use ncm_transport_reqwest::ReqwestTransport;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let core = ncm_core::Client::builder()
        .transport(ReqwestTransport::new()?)
        .build();
    let client = Client::from_core(core);
    let mut session = client.new_session();

    let id = std::env::args()
        .nth(1)
        .and_then(|raw| raw.parse::<u64>().ok())
        .unwrap_or(33894312);

    let response = client
        .song_url_v1()
        .ids([id])
        .level(Level::Exhigh)
        .execute(&mut session)
        .await?;

    println!("code = {}", response.code);
    if let Some(message) = response.message() {
        println!("message = {message}");
    }
    for item in response.into_result()? {
        println!(
            "id={} br={:?} fee={:?} url={:?} trial={:?}",
            item.id, item.br, item.fee, item.url, item.free_trial_info
        );
    }
    Ok(())
}
