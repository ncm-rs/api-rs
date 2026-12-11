//! HTTPS transport backed by reqwest and rustls.
//!
//! It honors the [`Transport`] contract:
//!
//! * redirects are **not** followed (`302` endpoints need the `Location`);
//! * no cookie jar (session cookies are owned by `ncm-core`);
//! * no transparent gzip (xeapi gzip is application-level);
//! * no retries.

use std::time::Duration;

use bytes::{Bytes, BytesMut};

use super::{BoxFuture, MAX_RESPONSE_BYTES, Transport, TransportError};

#[derive(Debug, Clone)]
pub struct ReqwestTransport {
    client: Result<reqwest::Client, TransportError>,
}

impl ReqwestTransport {
    /// Build an HTTPS transport with a 30-second request timeout.
    ///
    /// # Errors
    ///
    /// Returns a transport error if the HTTP client cannot be initialized.
    pub fn new() -> Result<Self, TransportError> {
        build_client().map(Self::with_client)
    }

    /// Use a client configured to satisfy the [`Transport`] contract.
    ///
    /// Disable redirects, the cookie store, decompression and request retries.
    pub fn with_client(client: reqwest::Client) -> Self {
        Self { client: Ok(client) }
    }
}

impl Default for ReqwestTransport {
    fn default() -> Self {
        Self {
            client: build_client(),
        }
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

            let client = self.client.as_ref().map_err(Clone::clone)?;
            let mut builder = client.request(parts.method, url);
            for (name, value) in parts.headers.iter() {
                builder = builder.header(name, value);
            }

            let response = builder.body(body).send().await.map_err(map_error)?;
            let status = response.status();
            let headers = response.headers().clone();
            let bytes = response_body(response, MAX_RESPONSE_BYTES).await?;

            let mut out = http::Response::new(bytes);
            *out.status_mut() = status;
            *out.headers_mut() = headers;
            Ok(out)
        })
    }
}

fn build_client() -> Result<reqwest::Client, TransportError> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .no_gzip()
        .no_brotli()
        .no_deflate()
        .no_zstd()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(map_error)
}

async fn response_body(
    mut response: reqwest::Response,
    limit: usize,
) -> Result<Bytes, TransportError> {
    if response
        .content_length()
        .is_some_and(|len| len > limit as u64)
    {
        return Err(TransportError::ResponseTooLarge { limit });
    }
    let mut body = BytesMut::new();
    while let Some(chunk) = response.chunk().await.map_err(map_error)? {
        if chunk.len() > limit - body.len() {
            return Err(TransportError::ResponseTooLarge { limit });
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body.freeze())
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

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::thread::{self, JoinHandle};

    use super::*;
    use crate::{Client, EnvelopeId};

    fn serve(response: &'static [u8]) -> (String, JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://localhost:{}", listener.local_addr().unwrap().port());
        let handler = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut input = BufReader::new(&mut stream);
            let mut line = String::new();
            loop {
                line.clear();
                assert_ne!(input.read_line(&mut line).unwrap(), 0);
                if line == "\r\n" {
                    break;
                }
            }
            stream.write_all(response).unwrap();
        });
        (origin, handler)
    }

    #[tokio::test]
    async fn default_transport_supports_dns_and_http_framing() {
        let (origin, handler) = serve(
            b"HTTP/1.1 200 OK\r\nConnection: close\r\nTransfer-Encoding: chunked\r\n\r\nc\r\n{\"code\":200}\r\n0\r\n\r\n",
        );
        let client = Client::builder().base_url(origin).build();
        let mut session = client.new_session();
        let response = client
            .raw("/api/example")
            .envelope(EnvelopeId::Plain)
            .execute_raw(&mut session)
            .await
            .unwrap();
        assert_eq!(response.json.unwrap()["code"], 200);
        handler.join().unwrap();
    }

    #[tokio::test]
    async fn wire_limit_checks_declared_and_chunked_bodies() {
        for fixture in [
            &b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 4\r\n\r\nbody"[..],
            &b"HTTP/1.1 200 OK\r\nConnection: close\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nbody\r\n0\r\n\r\n"[..],
        ] {
            let (origin, handler) = serve(fixture);
            let response = build_client().unwrap().get(origin).send().await.unwrap();
            assert!(matches!(
                response_body(response, 3).await,
                Err(TransportError::ResponseTooLarge { limit: 3 }),
            ));
            handler.join().unwrap();
        }
    }
}
