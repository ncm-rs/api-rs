use ncm_api::Client;
use ncm_api::prelude::RequestBuilder;
use ncm_core::Error;

/// Register a fresh anonymous identity (`MUSIC_A`).
///
/// The protocol pipeline stores the token from the body or `Set-Cookie`.
pub async fn register_anonymous(client: &Client) -> Result<(), Error> {
    let response = client.register_anonimous().execute_raw().await?;

    let json = response
        .json
        .ok_or_else(|| Error::Decode("register/anonimous: response is not JSON".into()))?;
    let code = json.get("code").and_then(|code| code.as_i64()).unwrap_or(0) as i32;
    if code != 200 {
        return Err(Error::Api {
            code,
            msg: json
                .get("message")
                .or_else(|| json.get("msg"))
                .and_then(|msg| msg.as_str())
                .unwrap_or("register/anonimous failed")
                .to_owned(),
        });
    }

    if !client.has_identity() {
        return Err(Error::Decode(
            "register/anonimous: no MUSIC_A in body or Set-Cookie".into(),
        ));
    }
    Ok(())
}

/// Register only when the session has neither `MUSIC_U` nor `MUSIC_A`.
pub async fn ensure_anonymous(client: &Client) -> Result<(), Error> {
    if client.has_identity() {
        return Ok(());
    }
    register_anonymous(client).await
}
