use std::ops::ControlFlow;

use ncm_api::Client;
use ncm_api::prelude::RequestBuilder;
use ncm_core::{Error, RequestSession, Session, SessionStore};
use ncm_crypto::md5_password;

/// Log in with an email address and a plaintext password.
pub async fn email(
    client: &Client,
    session: &mut Session,
    email: &str,
    password: &str,
) -> Result<(), Error> {
    email_with_session(client, session, email, password).await
}

/// Log in with an email address and a plaintext password through a shared session.
pub async fn email_store(
    client: &Client,
    store: &SessionStore,
    email: &str,
    password: &str,
) -> Result<(), Error> {
    email_with_session(client, store, email, password).await
}

/// Log in with a phone number and a plaintext password.
pub async fn cellphone_password(
    client: &Client,
    session: &mut Session,
    phone: &str,
    password: &str,
    countrycode: Option<&str>,
    secure_captcha: Option<&str>,
) -> Result<(), Error> {
    cellphone_password_with_session(
        client,
        session,
        phone,
        password,
        countrycode,
        secure_captcha,
    )
    .await
}

/// Log in with a phone number and a plaintext password through a shared session.
pub async fn cellphone_password_store(
    client: &Client,
    store: &SessionStore,
    phone: &str,
    password: &str,
    countrycode: Option<&str>,
    secure_captcha: Option<&str>,
) -> Result<(), Error> {
    cellphone_password_with_session(client, store, phone, password, countrycode, secure_captcha)
        .await
}

/// Log in with an SMS verification code.
pub async fn cellphone_captcha(
    client: &Client,
    session: &mut Session,
    phone: &str,
    captcha: &str,
    countrycode: Option<&str>,
    secure_captcha: Option<&str>,
) -> Result<(), Error> {
    cellphone_captcha_with_session(client, session, phone, captcha, countrycode, secure_captcha)
        .await
}

/// Log in with an SMS verification code through a shared session.
pub async fn cellphone_captcha_store(
    client: &Client,
    store: &SessionStore,
    phone: &str,
    captcha: &str,
    countrycode: Option<&str>,
    secure_captcha: Option<&str>,
) -> Result<(), Error> {
    cellphone_captcha_with_session(client, store, phone, captcha, countrycode, secure_captcha).await
}

/// Build the URL encoded in the QR login image.
pub fn qr_url(key: &str) -> String {
    format!("https://music.163.com/login?codekey={key}")
}

async fn email_with_session<'a>(
    client: &Client,
    session: impl Into<RequestSession<'a>> + Send,
    email: &str,
    password: &str,
) -> Result<(), Error> {
    let builder = client.login().email(email).password(md5_password(password));
    send_login(client, session, builder).await
}

async fn cellphone_password_with_session<'a>(
    client: &Client,
    session: impl Into<RequestSession<'a>> + Send,
    phone: &str,
    password: &str,
    countrycode: Option<&str>,
    secure_captcha: Option<&str>,
) -> Result<(), Error> {
    let mut builder = client
        .login_cellphone()
        .phone(phone)
        .password(md5_password(password));
    if let Some(countrycode) = countrycode {
        builder = builder.countrycode(countrycode);
    }
    if let Some(secure_captcha) = secure_captcha {
        builder = builder.secure_captcha(secure_captcha);
    }
    send_login(client, session, builder).await
}

async fn cellphone_captcha_with_session<'a>(
    client: &Client,
    session: impl Into<RequestSession<'a>> + Send,
    phone: &str,
    captcha: &str,
    countrycode: Option<&str>,
    secure_captcha: Option<&str>,
) -> Result<(), Error> {
    let mut builder = client
        .login_cellphone()
        .phone(phone)
        .password(captcha)
        .captcha(captcha);
    if let Some(countrycode) = countrycode {
        builder = builder.countrycode(countrycode);
    }
    if let Some(secure_captcha) = secure_captcha {
        builder = builder.secure_captcha(secure_captcha);
    }
    send_login(client, session, builder).await
}

async fn send_login<'a, B>(
    client: &Client,
    session: impl Into<RequestSession<'a>> + Send,
    builder: B,
) -> Result<(), Error>
where
    B: RequestBuilder + Send,
{
    client
        .handle()
        .send_with_session(
            session,
            move |_| Ok(ControlFlow::Continue(builder.prepare()?)),
            |_, response, _| {
                response
                    .into_api_response::<serde_json::Value>(B::LABEL)?
                    .check_code()
            },
        )
        .await
}
