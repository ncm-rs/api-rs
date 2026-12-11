use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use http::{HeaderMap, HeaderValue, Response, StatusCode};

#[cfg(feature = "reqwest-transport")]
mod reqwest;
#[cfg(feature = "reqwest-transport")]
pub use self::reqwest::ReqwestTransport;

#[cfg(feature = "reqwest-transport")]
pub(crate) use self::reqwest::ReqwestTransport as DefaultTransport;
#[cfg(not(feature = "reqwest-transport"))]
pub(crate) use TcpTransport as DefaultTransport;

pub(crate) const MAX_RESPONSE_BYTES: usize = 64 * 1024 * 1024;
const MAX_RESPONSE_HEAD_BYTES: usize = 64 * 1024;

pub type BoxFuture<'a, T> = Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;

#[derive(Clone, Debug, thiserror::Error)]
#[non_exhaustive]
pub enum TransportError {
    #[error("connect: {0}")]
    Connect(String),
    #[error("timeout")]
    Timeout,
    #[error("io: {0}")]
    Io(String),
    #[error("protocol: {0}")]
    Protocol(String),
    #[error("tls: {0}")]
    Tls(String),
    #[error("response body exceeds the {limit}-byte limit")]
    ResponseTooLarge { limit: usize },
}

/// The only I/O boundary of the pipeline.
///
/// Contract for implementors:
///
/// * send the request **as given**; do not add or merge cookies, do not follow
///   redirects, do not decompress bodies, do not retry;
/// * return status, headers and the raw body bytes;
/// * proxy, TLS backend, HTTP/2, timeouts and connection pooling are your
///   concern and are intentionally not expressed here.
///
/// Cookies, `Set-Cookie` merging, `NMTID` learning, xeapi session rotation and
/// retry policy are protocol semantics owned by `ncm-core`.
pub trait Transport: Send + Sync + 'static {
    fn execute<'a>(
        &'a self,
        request: http::Request<Bytes>,
    ) -> BoxFuture<'a, Result<http::Response<Bytes>, TransportError>>;
}

/// Minimal plain-HTTP transport for local IP addresses.
///
/// Supports Content-Length and connection-close framing. For HTTPS, DNS,
/// chunked responses or async I/O, use an HTTP client-backed transport.
#[derive(Debug, Clone)]
pub struct TcpTransport {
    pub connect_timeout: Duration,
    pub read_timeout: Duration,
}

impl Default for TcpTransport {
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(10),
            read_timeout: Duration::from_secs(30),
        }
    }
}

impl TcpTransport {
    fn call(&self, request: http::Request<Bytes>) -> Result<http::Response<Bytes>, TransportError> {
        let uri = request.uri();
        if uri.scheme_str() != Some("http") {
            return Err(TransportError::Protocol(
                "TcpTransport requires an http:// origin".into(),
            ));
        }
        let host = uri
            .host()
            .ok_or_else(|| TransportError::Protocol("request uri has no host".into()))?;
        let authority = uri.authority().expect("host requires an authority");
        let port = uri.port_u16().unwrap_or(80);
        let path = uri
            .path_and_query()
            .map(|p| p.as_str())
            .unwrap_or("/")
            .to_owned();

        let addr = format!("{host}:{port}");
        let stream = TcpStream::connect_timeout(
            &addr
                .parse()
                .map_err(|e: std::net::AddrParseError| TransportError::Connect(e.to_string()))?,
            self.connect_timeout,
        )
        .map_err(|e| TransportError::Connect(format!("{addr}: {e}")))?;
        stream
            .set_read_timeout(Some(self.read_timeout))
            .map_err(|e| TransportError::Io(e.to_string()))?;
        stream
            .set_write_timeout(Some(self.read_timeout))
            .map_err(|e| TransportError::Io(e.to_string()))?;

        let body = request.body().clone();
        let mut out = Vec::with_capacity(512 + body.len());
        write!(
            out,
            "{} {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n",
            request.method(),
            path,
            authority
        )
        .unwrap();
        for (name, value) in request.headers() {
            if name == http::header::HOST
                || name == http::header::CONTENT_LENGTH
                || name == http::header::CONNECTION
            {
                continue;
            }
            out.extend_from_slice(name.as_str().as_bytes());
            out.extend_from_slice(b": ");
            out.extend_from_slice(value.as_bytes());
            out.extend_from_slice(b"\r\n");
        }
        write!(out, "Content-Length: {}\r\n\r\n", body.len()).unwrap();
        out.extend_from_slice(&body);

        let mut stream = stream;
        stream
            .write_all(&out)
            .map_err(|e| TransportError::Io(e.to_string()))?;
        stream.flush().ok();

        let mut reader = BufReader::new(stream);
        let mut status_line = String::new();
        let mut head_bytes_left = MAX_RESPONSE_HEAD_BYTES;
        read_head_line(&mut reader, &mut status_line, &mut head_bytes_left)?;
        let status = status_line
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse::<u16>().ok())
            .ok_or_else(|| TransportError::Protocol(format!("bad status line: {status_line:?}")))?;

        let mut headers = HeaderMap::new();
        loop {
            let mut line = String::new();
            read_head_line(&mut reader, &mut line, &mut head_bytes_left)?;
            if line == "\r\n" || line == "\n" {
                break;
            }
            if let Some((name, value)) = line.split_once(':')
                && let (Ok(name), Ok(value)) = (
                    http::HeaderName::from_bytes(name.trim().as_bytes()),
                    HeaderValue::from_str(value.trim()),
                )
            {
                headers.append(name, value);
            }
        }

        let body_allowed = request.method() != http::Method::HEAD
            && !matches!(status, 100..=199 | 204 | 205 | 304);
        let mut body = Vec::new();
        if body_allowed {
            if headers.contains_key(http::header::TRANSFER_ENCODING) {
                return Err(TransportError::Protocol(
                    "TcpTransport does not support Transfer-Encoding".into(),
                ));
            }
            let length = headers
                .get(http::header::CONTENT_LENGTH)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok());
            if length.is_some_and(|len| len > MAX_RESPONSE_BYTES as u64) {
                return Err(TransportError::ResponseTooLarge {
                    limit: MAX_RESPONSE_BYTES,
                });
            }
            let read_limit = length.unwrap_or(MAX_RESPONSE_BYTES as u64 + 1);
            reader
                .take(read_limit)
                .read_to_end(&mut body)
                .map_err(|e| TransportError::Io(e.to_string()))?;
            if body.len() > MAX_RESPONSE_BYTES {
                return Err(TransportError::ResponseTooLarge {
                    limit: MAX_RESPONSE_BYTES,
                });
            }
            if length.is_some_and(|len| body.len() as u64 != len) {
                return Err(TransportError::Protocol(
                    "truncated HTTP response body".into(),
                ));
            }
        }

        let mut response = Response::new(Bytes::from(body));
        *response.status_mut() = StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_GATEWAY);
        *response.headers_mut() = headers;
        Ok(response)
    }
}

fn read_head_line(
    reader: &mut impl BufRead,
    line: &mut String,
    bytes_left: &mut usize,
) -> Result<(), TransportError> {
    let length = reader
        .take(*bytes_left as u64)
        .read_line(line)
        .map_err(|error| TransportError::Io(error.to_string()))?;
    *bytes_left -= length;
    if !line.ends_with('\n') {
        return Err(TransportError::Protocol(
            "HTTP response head is incomplete or too large".into(),
        ));
    }
    Ok(())
}

impl Transport for TcpTransport {
    fn execute<'a>(
        &'a self,
        request: http::Request<Bytes>,
    ) -> BoxFuture<'a, Result<http::Response<Bytes>, TransportError>> {
        Box::pin(async move { self.call(request) })
    }
}

type MockHandler = dyn Fn(&http::Request<Bytes>) -> http::Response<Bytes> + Send + Sync;

/// In-memory transport for unit tests, golden tests and FFI smoke tests.
#[derive(Clone)]
pub struct MockTransport {
    handler: Arc<MockHandler>,
}

impl MockTransport {
    pub fn new(
        handler: impl Fn(&http::Request<Bytes>) -> http::Response<Bytes> + Send + Sync + 'static,
    ) -> Self {
        Self {
            handler: Arc::new(handler),
        }
    }

    /// Always answer with the same JSON body.
    pub fn json(body: impl Into<String>) -> Self {
        let body = body.into();
        Self::new(move |_| {
            let mut response = Response::new(Bytes::from(body.clone()));
            response.headers_mut().insert(
                http::header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            );
            response
        })
    }
}

impl Transport for MockTransport {
    fn execute<'a>(
        &'a self,
        request: http::Request<Bytes>,
    ) -> BoxFuture<'a, Result<http::Response<Bytes>, TransportError>> {
        let response = (self.handler)(&request);
        Box::pin(async move { Ok(response) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn plain_tcp_rejects_https() {
        let request = http::Request::builder()
            .uri("https://127.0.0.1:9/")
            .body(Bytes::new())
            .unwrap();
        assert!(matches!(
            TcpTransport::default().execute(request).await,
            Err(TransportError::Protocol(message)) if message.contains("requires an http:// origin"),
        ));
    }
}
