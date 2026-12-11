use std::ops::ControlFlow;

use ncm_api::Client;
use ncm_api::prelude::RequestBuilder;
use ncm_core::{DecodedResponse, Error, RequestSession, Session, SessionStore};
use ncm_crypto::anonymous_username;

/// Register a fresh anonymous identity (`MUSIC_A`).
///
/// Derive the username from the session's device id and store the returned
/// identity in the same session.
///
/// # Errors
///
/// Returns [`Error::Decode`] if the response supplies neither a token nor a
/// valid `MUSIC_A` cookie.
pub async fn register_anonymous(client: &Client, session: &mut Session) -> Result<(), Error> {
    register(client, session.into(), false).await
}

/// Register only when the session has neither `MUSIC_U` nor `MUSIC_A`.
pub async fn ensure_anonymous(client: &Client, session: &mut Session) -> Result<(), Error> {
    register(client, session.into(), true).await
}

/// Register an anonymous identity through a shared session store.
pub async fn register_anonymous_store(client: &Client, store: &SessionStore) -> Result<(), Error> {
    register(client, store.into(), false).await
}

/// Register through a shared store only when it has no identity yet.
pub async fn ensure_anonymous_store(client: &Client, store: &SessionStore) -> Result<(), Error> {
    register(client, store.into(), true).await
}

async fn register(
    client: &Client,
    session: RequestSession<'_>,
    only_if_missing: bool,
) -> Result<(), Error> {
    client
        .handle()
        .send_with_session(
            session,
            |snapshot| {
                if only_if_missing && snapshot.has_identity_at(client.now_ms()) {
                    return Ok(ControlFlow::Break(()));
                }
                client
                    .register_anonimous()
                    .username(anonymous_username(&snapshot.device_id))
                    .prepare()
                    .map(ControlFlow::Continue)
            },
            store_registration,
        )
        .await
}

fn store_registration(
    session: &mut Session,
    response: DecodedResponse,
    received_at: u64,
) -> Result<(), Error> {
    let sets_music_a = response.sets_cookie("MUSIC_A");
    let response = response.into_api_response::<serde_json::Value>("register/anonimous")?;
    response.check_code()?;
    let cookie_token = if sets_music_a {
        session.cookie_at("MUSIC_A", received_at)
    } else {
        None
    };
    if let Some(token) = response
        .extra
        .get("token")
        .and_then(|token| token.as_str())
        .filter(|token| !token.is_empty())
    {
        // An identical Set-Cookie already carries the server's expiry deadline.
        if cookie_token != Some(token) {
            session.set_cookie("MUSIC_A", token);
        }
    } else if cookie_token.is_none() {
        return Err(Error::Decode(
            "register/anonimous: no MUSIC_A in body or Set-Cookie".into(),
        ));
    }
    Ok(())
}
