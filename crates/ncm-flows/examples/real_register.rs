//! Register an anonymous identity against the real upstream.
//!
//!     cargo run -p ncm-flows --example real_register

use ncm_api::Client;
use ncm_transport_reqwest::ReqwestTransport;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let core = ncm_core::Client::builder()
        .transport(ReqwestTransport::new()?)
        .build();
    let client = Client::from_core(core);

    println!("device_id = {}", client.device_id());
    match ncm_flows::identity::register_anonymous(&client).await {
        Ok(()) => {
            let session = client.session().read().unwrap();
            println!("has_identity = {}", session.has_identity());
            println!("cookies = {:?}", session.cookies.keys().collect::<Vec<_>>());
        }
        Err(error) => println!("error = {error}"),
    }
    Ok(())
}
