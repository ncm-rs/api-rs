use ncm_api::Client;
use ncm_api::prelude::{RegisterAnonimousSetters, RequestBuilder};
use ncm_core::Error;

/// Register a fresh anonymous identity (`MUSIC_A`).
///
/// The upstream returns the token in the response body (`token`), not only via
/// `Set-Cookie`; both are handled.
pub async fn register_anonymous(client: &Client) -> Result<(), Error> {
    let username = ncm_crypto::anonymous_username(&client.device_id());
    let response = client
        .register_anonimous()
        .username(username)
        .execute_raw()
        .await?;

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

    if let Some(token) = json.get("token").and_then(|token| token.as_str()) {
        client
            .session()
            .write()
            .expect("session lock")
            .set_cookie("MUSIC_A", token);
    } else if !client
        .session()
        .read()
        .expect("session lock")
        .has_identity()
    {
        return Err(Error::Decode(
            "register/anonimous: no MUSIC_A in body or Set-Cookie".into(),
        ));
    }
    Ok(())
}

/// Register only when the session has neither `MUSIC_U` nor `MUSIC_A`.
pub async fn ensure_anonymous(client: &Client) -> Result<(), Error> {
    if client
        .session()
        .read()
        .expect("session lock")
        .has_identity()
    {
        return Ok(());
    }
    register_anonymous(client).await
}
