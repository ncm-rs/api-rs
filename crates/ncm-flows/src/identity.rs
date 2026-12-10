use ncm_api::Client;
use ncm_api::prelude::{RegisterAnonimousSetters, RequestBuilder};
use ncm_core::{DecodedResponse, Error, Session};
use ncm_crypto::anonymous_username;

/// Register a fresh anonymous identity (`MUSIC_A`).
///
/// Derive the username from the request's device id and store the returned
/// identity in the same session.
pub async fn register_anonymous(client: &Client) -> Result<(), Error> {
    client
        .handle()
        .send_with_session(
            |session| {
                client
                    .register_anonimous()
                    .username(anonymous_username(&session.device_id))
                    .prepare()
            },
            store_registration,
        )
        .await
}

fn store_registration(
    session: &mut Session,
    response: DecodedResponse,
    now_ms: u64,
) -> Result<(), Error> {
    let json = response
        .json
        .ok_or_else(|| Error::Decode("register/anonimous: response is not JSON".into()))?;
    let code = json
        .get("code")
        .and_then(|value| value.as_i64())
        .and_then(|code| i32::try_from(code).ok())
        .unwrap_or(0);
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

    if let Some(token) = json
        .get("token")
        .and_then(|token| token.as_str())
        .filter(|token| !token.is_empty())
    {
        session.set_cookie("MUSIC_A", token);
    }
    if !session.has_identity_at(now_ms) {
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
