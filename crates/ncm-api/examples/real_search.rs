//! Real anonymous eapi call.
//!
//!     cargo run -p ncm-api --example real_search -- 海阔天空
//!
//! Requires network access. `code = 460` means the egress IP is being risk
//! controlled by upstream; it is not a client bug.

use ncm_api::prelude::*;
use ncm_api::{Client, SearchType};
use ncm_transport_reqwest::ReqwestTransport;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let core = ncm_core::Client::builder()
        .transport(ReqwestTransport::new()?)
        .build();
    let client = Client::from_core(core);
    let mut session = client.new_session();

    let keyword = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "海阔天空".to_owned());

    let response = client
        .search_get()
        .keyword(keyword)
        .search_type(SearchType::Song)
        .limit(3)
        .offset(0)
        .execute(&mut session)
        .await?;

    println!("code = {}", response.code);
    if let Some(message) = response.message() {
        println!("message = {message}");
    }
    match response.payload() {
        Some(payload) => println!("{}", serde_json::to_string_pretty(payload)?),
        None => println!("no payload"),
    }
    Ok(())
}
