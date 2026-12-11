//! Register an anonymous identity against the real upstream.
//!
//!     cargo run -p ncm-flows --example real_register

use ncm_api::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    let mut session = client.new_session();

    println!("device_id = {}", session.device_id);
    match ncm_flows::identity::register_anonymous(&client, &mut session).await {
        Ok(()) => {
            println!("has_identity = {}", session.has_identity());
            println!("cookies = {:?}", session.cookies.keys().collect::<Vec<_>>());
        }
        Err(error) => println!("error = {error}"),
    }
    Ok(())
}
