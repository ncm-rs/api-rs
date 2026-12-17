//! Web `d` registration for `r=1` check tokens.
//!
//! This is intentionally a hand-written HTTP/1.1 request over rustls: the
//! `/v3/d` endpoint is sensitive to the request shape (browser header order,
//! ALPN and connection handling), not just the TLS library.

#[cfg(feature = "web-checktoken")]
mod web {
    use std::sync::Arc;
    use std::time::Duration;

    use ncm_core::Error;
    use rustls::pki_types::ServerName;
    use rustls::{ClientConfig, RootCertStore};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpStream;
    use tokio_rustls::TlsConnector;

    use crate::webr1_cipher;
    use crate::webr1_payload::{UA, fresh_payload, urlencode};

    const HOST: &str = "ac.dun.163.com";
    const PATH: &str = "/v3/d?v=602a5ad7&cb=__wmjsonp_webr1";
    const REGISTRATION_TIMEOUT: Duration = Duration::from_secs(10);
    const MAX_RESPONSE_BYTES: usize = 64 * 1024;

    fn net_error(context: &str, error: impl std::fmt::Display) -> Error {
        Error::AntiCheat(format!("web d {context}: {error}"))
    }

    fn tls_config() -> ClientConfig {
        let mut roots = RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let mut cfg = ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth();
        cfg.alpn_protocols = vec![b"http/1.1".to_vec()];
        cfg
    }

    fn decode_chunked(body: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut pos = 0usize;
        while pos < body.len() {
            let line_end = body[pos..].iter().position(|&b| b == b'\n').unwrap_or(0) + pos;
            let line = String::from_utf8_lossy(&body[pos..line_end])
                .trim()
                .to_string();
            let size =
                usize::from_str_radix(line.split(';').next().unwrap_or("0"), 16).unwrap_or(0);
            pos = line_end + 1;
            if size == 0 || pos + size > body.len() {
                break;
            }
            out.extend_from_slice(&body[pos..pos + size]);
            pos += size + 2;
        }
        out
    }

    /// Register a fresh web `d` (WEB_DID). Returns the 32-char `d`.
    pub async fn mint_web_d() -> Result<String, Error> {
        tokio::time::timeout(REGISTRATION_TIMEOUT, mint_web_d_inner())
            .await
            .map_err(|_| Error::AntiCheat("web d registration timed out".into()))?
    }

    async fn mint_web_d_inner() -> Result<String, Error> {
        let plain = fresh_payload();
        let plain_i8: Vec<i8> = plain.iter().map(|&x| x as i8).collect();
        let mut rand4 = [0i8; 4];
        let mut rb = [0u8; 4];
        getrandom::getrandom(&mut rb).map_err(|e| Error::AntiCheat(format!("web d rng: {e}")))?;
        for i in 0..4 {
            rand4[i] = rb[i] as i8;
        }
        let encrypted = webr1_cipher::encrypt_body(&plain_i8, rand4);
        let form = format!("d={}", urlencode(&encrypted));

        let connector = TlsConnector::from(Arc::new(tls_config()));
        let tcp = TcpStream::connect((HOST, 443))
            .await
            .map_err(|e| net_error("connect", e))?;
        let name = ServerName::try_from(HOST)
            .map_err(|e| net_error("server name", e))?
            .to_owned();
        let mut tls = connector
            .connect(name, tcp)
            .await
            .map_err(|e| net_error("tls", e))?;

        let req = format!(
            "POST {PATH} HTTP/1.1\r\n\
             Host: {HOST}\r\n\
             User-Agent: {UA}\r\n\
             sec-ch-ua: \"Google Chrome\";v=\"149\", \"Chromium\";v=\"149\", \"Not)A;Brand\";v=\"24\"\r\n\
             sec-ch-ua-mobile: ?0\r\n\
             sec-ch-ua-platform: \"Windows\"\r\n\
             Accept: */*\r\n\
             Accept-Language: zh-CN,zh;q=0.9\r\n\
             Content-Type: application/x-www-form-urlencoded\r\n\
             Origin: https://music.163.com\r\n\
             Referer: https://music.163.com/\r\n\
             Sec-Fetch-Dest: empty\r\n\
             Sec-Fetch-Mode: cors\r\n\
             Sec-Fetch-Site: same-site\r\n\
             Content-Length: {}\r\n\
             Connection: close\r\n\r\n{}",
            form.len(),
            form
        );
        tls.write_all(req.as_bytes())
            .await
            .map_err(|e| net_error("write", e))?;
        tls.flush().await.map_err(|e| net_error("flush", e))?;

        let mut buf = Vec::with_capacity(4096);
        let read = (&mut tls)
            .take(MAX_RESPONSE_BYTES as u64 + 1)
            .read_to_end(&mut buf)
            .await;
        if buf.len() > MAX_RESPONSE_BYTES {
            return Err(Error::AntiCheat(
                "web d: response exceeds the 64 KiB limit".into(),
            ));
        }
        if buf.is_empty() {
            read.map_err(|error| net_error("read", error))?;
        }
        if buf.is_empty() {
            return Err(Error::AntiCheat("web d: empty TLS response".into()));
        }
        let sep = buf
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .ok_or_else(|| Error::AntiCheat("web d: malformed response".into()))?;
        let head = String::from_utf8_lossy(&buf[..sep]);
        let status = head.lines().next().unwrap_or("");
        let mut body = buf[sep + 4..].to_vec();
        if head
            .to_ascii_lowercase()
            .contains("transfer-encoding: chunked")
        {
            body = decode_chunked(&body);
        }
        let body = String::from_utf8_lossy(&body).to_string();
        let preview: String = body.chars().take(200).collect();
        if !status.contains("200") {
            return Err(Error::AntiCheat(format!(
                "web d http: {status} {}",
                preview
            )));
        }
        let start = body
            .find('[')
            .ok_or_else(|| Error::AntiCheat("web d: no JSONP array".into()))?;
        let end = body
            .rfind(']')
            .ok_or_else(|| Error::AntiCheat("web d: no JSONP array".into()))?;
        let arr: Vec<serde_json::Value> = serde_json::from_str(&body[start..=end])
            .map_err(|e| Error::AntiCheat(format!("web d json: {e}")))?;
        if arr.first().and_then(|v| v.as_i64()) != Some(200) {
            return Err(Error::AntiCheat(format!("web d server: {preview}")));
        }
        arr.get(3)
            .and_then(|v| v.as_str())
            .map(str::to_owned)
            .ok_or_else(|| Error::AntiCheat("web d: no d in response".into()))
    }
}

#[cfg(feature = "web-checktoken")]
pub use web::mint_web_d;
