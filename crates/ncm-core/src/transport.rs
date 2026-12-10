use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use http::{HeaderMap, HeaderValue, Response, StatusCode};

pub type BoxFuture<'a, T> = Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;

#[derive(Debug, thiserror::Error)]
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

/// Minimal plain-HTTP transport used by tests and local proxies.
///
/// It intentionally does not implement TLS. Real deployments should plug in a
/// `reqwest`/`hyper` backed [`Transport`]; the point of the trait is that the
/// pipeline cannot tell the difference.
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
        let host = uri
            .host()
            .ok_or_else(|| TransportError::Protocol("request uri has no host".into()))?;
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
            host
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
        reader
            .read_line(&mut status_line)
            .map_err(|e| TransportError::Io(e.to_string()))?;
        let status = status_line
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse::<u16>().ok())
            .ok_or_else(|| TransportError::Protocol(format!("bad status line: {status_line:?}")))?;

        let mut headers = HeaderMap::new();
        loop {
            let mut line = String::new();
            reader
                .read_line(&mut line)
                .map_err(|e| TransportError::Io(e.to_string()))?;
            if line == "\r\n" || line == "\n" || line.is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':') {
                if let (Ok(name), Ok(value)) = (
                    http::HeaderName::from_bytes(name.trim().as_bytes()),
                    HeaderValue::from_str(value.trim()),
                ) {
                    headers.append(name, value);
                }
            }
        }

        let mut body = Vec::new();
        match headers
            .get(http::header::CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<usize>().ok())
        {
            Some(len) => {
                body.resize(len, 0);
                reader
                    .read_exact(&mut body)
                    .map_err(|e| TransportError::Io(e.to_string()))?;
            }
            None => {
                reader
                    .read_to_end(&mut body)
                    .map_err(|e| TransportError::Io(e.to_string()))?;
            }
        }

        let mut response = Response::new(Bytes::from(body));
        *response.status_mut() = StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_GATEWAY);
        *response.headers_mut() = headers;
        Ok(response)
    }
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
