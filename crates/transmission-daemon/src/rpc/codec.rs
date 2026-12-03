//! HTTP body framing and JSON response encoding.

use std::time::Duration;

use bytes::Bytes;
use http::header::{ACCEPT_ENCODING, CONTENT_ENCODING, CONTENT_LENGTH, CONTENT_TYPE, VARY};
use http::{HeaderMap, HeaderValue, Request, Response, StatusCode, Version};
use http_body_util::{BodyExt as _, Full, LengthLimitError, Limited};
use hyper::body::Body;
use serde_json::Value;

#[cfg(test)]
mod tests;

pub(crate) const HEADER_LIMIT: usize = 16 * 1024;
/// Default cap for general RPC request bodies.
pub(crate) const BODY_LIMIT: usize = 32 * 1024 * 1024;
/// Large enough for a base64 `.torrent` in `torrent-add` (up to ~36 MiB) plus envelope.
pub(crate) const TORRENT_ADD_LIMIT: usize = 48 * 1024 * 1024;
pub(crate) const GZIP_MIN: usize = 4 * 1024;
const GZIP_OFF_REACTOR: usize = 64 * 1024;
const BODY_DEADLINE: Duration = Duration::from_secs(15);

pub(crate) type HttpResponse = Response<Full<Bytes>>;

pub(crate) fn headers_fit<B>(request: &Request<B>) -> bool {
    let version_len = match request.version() {
        Version::HTTP_09 => 0,
        _ => "HTTP/1.1".len(),
    };
    let start_line =
        request.method().as_str().len() + request.uri().to_string().len() + version_len + 4;
    request
        .headers()
        .iter()
        .fold(start_line + 2, |size, (name, value)| {
            size.saturating_add(name.as_str().len() + value.as_bytes().len() + 4)
        })
        <= HEADER_LIMIT
}

#[cfg(test)]
pub(crate) fn check_declared_length(headers: &HeaderMap) -> Result<(), StatusCode> {
    check_declared_length_capped(headers, BODY_LIMIT)
}

pub(crate) fn check_declared_length_capped(
    headers: &HeaderMap,
    cap: usize,
) -> Result<(), StatusCode> {
    let Some(value) = headers.get(CONTENT_LENGTH) else {
        return Ok(());
    };
    let length = value
        .to_str()
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or(StatusCode::BAD_REQUEST)?;
    if length > cap as u64 {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }
    Ok(())
}

#[cfg(test)]
pub(crate) async fn read_body<B>(body: B) -> Result<Bytes, StatusCode>
where
    B: Body + Send,
    B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
{
    read_body_capped(body, BODY_LIMIT).await
}

/// True when `body` names `torrent-add` / `torrent_add` (single or batch).
pub(crate) fn is_torrent_add(body: &[u8]) -> bool {
    #[derive(serde::Deserialize)]
    struct Call {
        method: Option<String>,
    }
    let named = |call: &Call| matches!(call.method.as_deref(), Some("torrent-add" | "torrent_add"));
    match serde_json::from_slice::<Call>(body) {
        Ok(call) => named(&call),
        Err(_) => serde_json::from_slice::<Vec<Call>>(body)
            .is_ok_and(|calls| !calls.is_empty() && calls.iter().all(named)),
    }
}

/// Enforces the 32 MiB default unless the body is a `torrent-add` (48 MiB).
pub(crate) fn enforce_body_class(body: &[u8]) -> Result<(), StatusCode> {
    if body.len() > BODY_LIMIT && !is_torrent_add(body) {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }
    Ok(())
}

pub(crate) async fn read_body_capped<B>(body: B, cap: usize) -> Result<Bytes, StatusCode>
where
    B: Body + Send,
    B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
{
    let collected = tokio::time::timeout(BODY_DEADLINE, Limited::new(body, cap).collect())
        .await
        .map_err(|_| StatusCode::REQUEST_TIMEOUT)?
        .map_err(|error| {
            if error.is::<LengthLimitError>() {
                StatusCode::PAYLOAD_TOO_LARGE
            } else {
                StatusCode::BAD_REQUEST
            }
        })?;
    Ok(collected.to_bytes())
}

pub(crate) fn accepts_gzip(headers: &HeaderMap) -> bool {
    headers
        .get_all(ACCEPT_ENCODING)
        .iter()
        .filter_map(|header| header.to_str().ok())
        .flat_map(|value| value.split(','))
        .any(|coding| {
            let mut parts = coding.split(';').map(str::trim);
            if !parts
                .next()
                .is_some_and(|name| name.eq_ignore_ascii_case("gzip"))
            {
                return false;
            }
            parts.all(|parameter| {
                parameter.split_once('=').is_none_or(|(name, value)| {
                    !name.trim().eq_ignore_ascii_case("q")
                        || value
                            .trim()
                            .parse::<f32>()
                            .is_ok_and(|q| 0.0 < q && q <= 1.0)
                })
            })
        })
}

pub(crate) fn empty(status: StatusCode) -> HttpResponse {
    let mut response = Response::new(Full::new(Bytes::new()));
    *response.status_mut() = status;
    response
}

#[cfg(test)]
pub(crate) fn json_response(status: StatusCode, value: Value, gzip: bool) -> HttpResponse {
    let Ok(plain) = serde_json::to_vec(&value) else {
        return empty(StatusCode::INTERNAL_SERVER_ERROR);
    };
    let compressed = (gzip && plain.len() > GZIP_MIN)
        .then(|| gzip_level1(&plain))
        .filter(|bytes| bytes.len() < plain.len());
    finish(status, plain, compressed)
}

/// Gzip member (10-byte header, deflate level 1, CRC32 + ISIZE trailer).
pub(crate) fn gzip_level1(input: &[u8]) -> Vec<u8> {
    const HEADER: [u8; 10] = [0x1F, 0x8B, 0x08, 0x00, 0, 0, 0, 0, 0x00, 0xFF];
    let deflated = miniz_oxide::deflate::compress_to_vec(input, 1);
    let mut out = Vec::with_capacity(HEADER.len() + deflated.len() + 8);
    out.extend_from_slice(&HEADER);
    out.extend_from_slice(&deflated);
    out.extend_from_slice(&tr_codec::gzip::crc32_ieee(input).to_le_bytes());
    out.extend_from_slice(&(input.len() as u32).to_le_bytes());
    out
}

/// Encodes a JSON response; gzip applies only above 4 KiB and large bodies compress off-reactor.
pub(crate) async fn json_response_async(
    status: StatusCode,
    value: Value,
    gzip: bool,
) -> HttpResponse {
    let Ok(plain) = serde_json::to_vec(&value) else {
        return empty(StatusCode::INTERNAL_SERVER_ERROR);
    };
    if !gzip || plain.len() <= GZIP_MIN {
        return finish(status, plain, None);
    }
    if plain.len() <= GZIP_OFF_REACTOR {
        let compressed = Some(gzip_level1(&plain)).filter(|b| b.len() < plain.len());
        return finish(status, plain, compressed);
    }
    match crate::rpc::BoundRpcServer::run_blocking(move || {
        let compressed = Some(gzip_level1(&plain)).filter(|b| b.len() < plain.len());
        (plain, compressed)
    })
    .await
    {
        Ok((plain, compressed)) => finish(status, plain, compressed),
        Err(_) => empty(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

fn finish(status: StatusCode, plain: Vec<u8>, compressed: Option<Vec<u8>>) -> HttpResponse {
    let encoding = compressed
        .is_some()
        .then_some(HeaderValue::from_static("gzip"));
    let mut response = Response::new(Full::new(Bytes::from(compressed.unwrap_or(plain))));
    *response.status_mut() = status;
    let headers = response.headers_mut();
    headers.insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/json; charset=UTF-8"),
    );
    headers.insert(VARY, HeaderValue::from_static("Accept-Encoding"));
    if let Some(value) = encoding {
        headers.insert(CONTENT_ENCODING, value);
    }
    response
}
