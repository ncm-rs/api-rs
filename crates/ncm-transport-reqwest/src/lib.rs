//! Real HTTPS transport for `ncm-core`, backed by `reqwest` + rustls.
//!
//! It honors the [`Transport`] contract:
//!
//! * redirects are **not** followed (`302` endpoints need the `Location`);
//! * no cookie jar (session cookies are owned by `ncm-core`);
//! * no transparent gzip (xeapi gzip is application-level);
//! * no retries.

use std::time::Duration;

use bytes::Bytes;
use ncm_core::{BoxFuture, Transport, TransportError};

#[derive(Debug, Clone)]
pub struct ReqwestTransport {
    client: reqwest::Client,
}

impl ReqwestTransport {
    /// 30s request timeout, no redirects, no cookie store.
    pub fn new() -> Result<Self, TransportError> {
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(map_error)?;
        Ok(Self { client })
    }

    /// Bring your own client (proxy, TLS backend, timeouts). Keep redirects
    /// disabled and don't enable a cookie store, or `302` endpoints and the
    /// session model will misbehave.
    pub fn with_client(client: reqwest::Client) -> Self {
        Self { client }
    }
}

impl Default for ReqwestTransport {
    fn default() -> Self {
        Self::new().expect("reqwest client")
    }
}

impl Transport for ReqwestTransport {
    fn execute<'a>(
        &'a self,
        request: http::Request<Bytes>,
    ) -> BoxFuture<'a, Result<http::Response<Bytes>, TransportError>> {
        Box::pin(async move {
            let (parts, body) = request.into_parts();
            let url = parts.uri.to_string();

            let mut builder = self.client.request(parts.method, url);
            for (name, value) in parts.headers.iter() {
                builder = builder.header(name, value);
            }

            let response = builder.body(body).send().await.map_err(map_error)?;
            let status = response.status();
            let headers = response.headers().clone();
            let bytes = response.bytes().await.map_err(map_error)?;

            let mut out = http::Response::new(bytes);
            *out.status_mut() = status;
            *out.headers_mut() = headers;
            Ok(out)
        })
    }
}

fn map_error(error: reqwest::Error) -> TransportError {
    if error.is_timeout() {
        TransportError::Timeout
    } else if error.is_connect() {
        TransportError::Connect(error.to_string())
    } else {
        TransportError::Protocol(error.to_string())
    }
}
