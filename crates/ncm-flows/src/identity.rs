use ncm_api::Client;
use ncm_api::prelude::{RegisterAnonimousSetters, RequestBuilder};
use ncm_core::{DecodedResponse, Error, Session, SessionStore};
use ncm_crypto::anonymous_username;

/// Register a fresh anonymous identity (`MUSIC_A`).
///
/// Derive the username from the session's device id and store the returned
/// identity in the same session.
pub async fn register_anonymous(client: &Client, session: &mut Session) -> Result<(), Error> {
    let username = anonymous_username(&session.device_id);
    let spec = client.register_anonimous().username(username).prepare()?;
    let response = client.handle().send(session, spec).await?;
    store_registration(client, session, response)
}

fn store_registration(
    client: &Client,
    session: &mut Session,
    response: DecodedResponse,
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
    if !session.has_identity_at(client.now_ms()) {
        return Err(Error::Decode(
            "register/anonimous: no MUSIC_A in body or Set-Cookie".into(),
        ));
    }
    Ok(())
}

/// Register only when the session has neither `MUSIC_U` nor `MUSIC_A`.
pub async fn ensure_anonymous(client: &Client, session: &mut Session) -> Result<(), Error> {
    if session.has_identity() {
        return Ok(());
    }
    register_anonymous(client, session).await
}

/// Register an anonymous identity through a shared session store.
pub async fn register_anonymous_store(client: &Client, store: &SessionStore) -> Result<(), Error> {
    let snapshot = store.snapshot();
    let username = anonymous_username(&snapshot.state.device_id);
    let spec = client.register_anonimous().username(username).prepare()?;
    let response = client.handle().send_store(store, spec).await?;
    store_registration_store(client, store, response)
}

fn store_registration_store(
    client: &Client,
    store: &SessionStore,
    response: DecodedResponse,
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

    let snapshot = store.snapshot();
    let mut updated = snapshot.state.clone();
    if let Some(token) = json
        .get("token")
        .and_then(|token| token.as_str())
        .filter(|token| !token.is_empty())
    {
        updated.set_cookie("MUSIC_A", token);
    }
    let committed = store.commit(&snapshot.state, &updated, snapshot.epoch);
    if !committed.has_identity_at(client.now_ms()) {
        return Err(Error::Decode(
            "register/anonimous: no MUSIC_A in body or Set-Cookie".into(),
        ));
    }
    Ok(())
}

/// Register through a shared store only when it has no identity yet.
pub async fn ensure_anonymous_store(client: &Client, store: &SessionStore) -> Result<(), Error> {
    if store.snapshot().state.has_identity() {
        return Ok(());
    }
    register_anonymous_store(client, store).await
}
