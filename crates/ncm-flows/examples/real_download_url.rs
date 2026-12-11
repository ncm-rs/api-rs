//! Real upstream check for `song::download_url`.
//!
//!     cargo run -p ncm-flows --example real_download_url -- 33894312

use ncm_api::{Client, Level};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    let mut session = client.new_session();

    let id = std::env::args()
        .nth(1)
        .and_then(|raw| raw.parse::<u64>().ok())
        .unwrap_or(33894312);

    match ncm_flows::song::download_url(&client, &mut session, id, Level::Exhigh, Some(true)).await
    {
        Ok(url) => println!("url = {url}"),
        Err(error) => println!("error = {error}"),
    }
    Ok(())
}
