use std::io::Read;

use bytes::Bytes;
use flate2::read::{DeflateDecoder, MultiGzDecoder, ZlibDecoder};
use http::{HeaderMap, HeaderValue, Request, Response, header};

use super::{CallContext, DecodedBody, Envelope, endpoint, random_bytes, split_response};
use crate::error::Error;
use crate::transport::MAX_RESPONSE_BYTES;
use crate::types::{CallSpec, EnvelopeId};

const MAX_UPLOAD_BYTES: usize = 10 * 1024 * 1024;
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; WOW64) AppleWebKit/537.36 (KHTML, like Gecko) Safari/537.36 Chrome/91.0.4472.164 NeteaseMusicDesktop/";

/// Seal one client log file and send it as a multipart upload.
pub struct NcblEnvelope;

impl Envelope for NcblEnvelope {
    fn id(&self) -> EnvelopeId {
        EnvelopeId::Ncbl
    }

    fn seal(&self, spec: &CallSpec, ctx: &CallContext<'_>) -> Result<Request<Bytes>, Error> {
        let field = |name: &str| {
            spec.params
                .get(name)
                .and_then(|value| value.as_str())
                .ok_or_else(|| Error::Build(format!("NCBL upload requires string field {name}")))
        };
        let meta = field("meta")?;
        let record = field("record")?;
        let file_name = field("file_name")?;
        let mut cookie = HeaderValue::from_str(field("cookie")?).map_err(http::Error::from)?;
        cookie.set_sensitive(true);
        let app_version = field("app_version")?;
        if file_name.is_empty()
            || file_name
                .chars()
                .any(|ch| ch.is_control() || matches!(ch, '"' | '\\'))
        {
            return Err(Error::Build("invalid NCBL multipart filename".into()));
        }

        let key = random_bytes(ctx);
        let uuid = random_bytes(ctx);
        let seq = u16::from_le_bytes(random_bytes(ctx));
        let payload = ncm_crypto::ncbl::seal(meta.as_bytes(), record.as_bytes(), key, uuid, seq)?;

        let mut boundary_uuid = random_bytes::<16>(ctx);
        boundary_uuid[6] = (boundary_uuid[6] & 0x0f) | 0x40;
        boundary_uuid[8] = (boundary_uuid[8] & 0x3f) | 0x80;
        let boundary = hex::encode(boundary_uuid);
        let body = multipart(&boundary, file_name, &payload)?;
        let url = endpoint(spec.host.resolve(ctx.profile, self.id()), "", &spec.path);
        Ok(Request::builder()
            .method(spec.method.clone())
            .uri(url)
            .header(
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            )
            .header(header::CONTENT_LENGTH, body.len())
            .header(header::REFERER, "https://music.163.com/di")
            .header(header::USER_AGENT, format!("{USER_AGENT}{app_version}"))
            .header(header::ACCEPT, "application/json, text/plain, */*")
            .header(header::ACCEPT_ENCODING, "gzip,deflate")
            .header(header::ACCEPT_LANGUAGE, "zh-CN,zh;q=0.8")
            .header(header::COOKIE, cookie)
            .body(body)?)
    }

    fn open(
        &self,
        response: Response<Bytes>,
        _ctx: &CallContext<'_>,
    ) -> Result<DecodedBody, Error> {
        let body = decode_http_body(response.headers(), response.body(), MAX_RESPONSE_BYTES)?;
        Ok(split_response(response, body))
    }
}

fn multipart(boundary: &str, file_name: &str, payload: &[u8]) -> Result<Bytes, Error> {
    let prefix =
        format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"");
    const PART_TYPE: &str = "\"\r\nContent-Type: multipart/form-data\r\n\r\n";
    let suffix = format!("\r\n--{boundary}--\r\n");
    let parts = [
        prefix.as_bytes(),
        file_name.as_bytes(),
        PART_TYPE.as_bytes(),
        payload,
        suffix.as_bytes(),
    ];
    let len = parts
        .iter()
        .fold(0usize, |len, part| len.saturating_add(part.len()));
    if len > MAX_UPLOAD_BYTES {
        return Err(Error::Build(format!(
            "NCBL multipart body exceeds the {MAX_UPLOAD_BYTES}-byte limit"
        )));
    }
    let mut body = Vec::with_capacity(len);
    for part in parts {
        body.extend_from_slice(part);
    }
    Ok(Bytes::from(body))
}

fn decode_http_body(headers: &HeaderMap, body: &Bytes, limit: usize) -> Result<Bytes, Error> {
    let mut decoded = body.clone();
    if decoded.is_empty() {
        return Ok(decoded);
    }
    let encodings = headers.get_all(header::CONTENT_ENCODING);
    for field in encodings.iter().rev() {
        let field = field
            .to_str()
            .map_err(|_| Error::Decode("invalid HTTP Content-Encoding".into()))?;
        // Senders list encodings in application order, so the outermost is last.
        for encoding in field.rsplit(',').map(str::trim) {
            decoded = match encoding.to_ascii_lowercase().as_str() {
                "" | "identity" => continue,
                "gzip" | "x-gzip" => read_bounded(MultiGzDecoder::new(decoded.as_ref()), limit)?,
                "deflate" if is_zlib(&decoded) => {
                    read_bounded(ZlibDecoder::new(decoded.as_ref()), limit)?
                }
                "deflate" => read_bounded(DeflateDecoder::new(decoded.as_ref()), limit)?,
                _ => {
                    return Err(Error::Decode(format!(
                        "unsupported HTTP Content-Encoding {encoding:?}"
                    )));
                }
            };
        }
    }
    if decoded.len() > limit {
        return Err(Error::Decode(format!(
            "NCBL response exceeds the {limit}-byte limit"
        )));
    }
    Ok(decoded)
}

// HTTP deflate uses zlib framing, but some servers send raw DEFLATE blocks.
fn is_zlib(bytes: &[u8]) -> bool {
    let [cmf, flg, ..] = bytes else { return false };
    cmf & 0x0f == 8 && cmf >> 4 <= 7 && u16::from_be_bytes([*cmf, *flg]).is_multiple_of(31)
}

fn read_bounded(reader: impl Read, limit: usize) -> Result<Bytes, Error> {
    let mut output = Vec::new();
    reader
        .take(limit as u64 + 1)
        .read_to_end(&mut output)
        .map_err(|error| Error::Decode(format!("NCBL HTTP decompression: {error}")))?;
    if output.len() > limit {
        return Err(Error::Decode(format!(
            "decoded NCBL response exceeds the {limit}-byte limit"
        )));
    }
    Ok(Bytes::from(output))
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use flate2::Compression;
    use flate2::write::{DeflateEncoder, GzEncoder, ZlibEncoder};

    use super::*;

    #[test]
    fn ncbl_http_decoding_limits_the_decompressed_gzip_and_deflate_body() {
        let json = br#"{"code":200}"#;
        let mut gzip = GzEncoder::new(Vec::new(), Compression::default());
        gzip.write_all(json).unwrap();
        let mut zlib = ZlibEncoder::new(Vec::new(), Compression::default());
        zlib.write_all(json).unwrap();
        let mut raw = DeflateEncoder::new(Vec::new(), Compression::default());
        raw.write_all(json).unwrap();
        for (encoding, bytes) in [
            ("gzip", gzip.finish().unwrap()),
            ("deflate", zlib.finish().unwrap()),
            ("deflate", raw.finish().unwrap()),
            ("identity", json.to_vec()),
        ] {
            let mut headers = HeaderMap::new();
            headers.insert(header::CONTENT_ENCODING, HeaderValue::from_static(encoding));
            let body = Bytes::from(bytes);
            assert_eq!(
                decode_http_body(&headers, &body, json.len())
                    .unwrap()
                    .as_ref(),
                json
            );
            assert!(matches!(
                decode_http_body(&headers, &body, json.len() - 1),
                Err(Error::Decode(_))
            ));
        }
        let mut headers = HeaderMap::new();
        headers.insert(header::CONTENT_ENCODING, HeaderValue::from_static("gzip"));
        assert!(matches!(
            decode_http_body(&headers, &Bytes::from_static(b"broken"), 256),
            Err(Error::Decode(_))
        ));
    }

    #[test]
    fn ncbl_applies_the_upload_limit_to_the_full_multipart_body() {
        let boundary = "00112233445546778899aabbccddeeff";
        let name = "op_10000_0_1";
        let overhead = multipart(boundary, name, &[]).unwrap().len();
        let payload = vec![0; MAX_UPLOAD_BYTES - overhead + 1];
        assert_eq!(
            multipart(boundary, name, &payload[1..]).unwrap().len(),
            MAX_UPLOAD_BYTES
        );
        assert!(matches!(
            multipart(boundary, name, &payload),
            Err(Error::Build(_))
        ));
    }
}
