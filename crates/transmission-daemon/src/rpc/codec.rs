//! HTTP body framing and JSON response encoding.

use std::time::Duration;

use bytes::Bytes;
use http::header::{ACCEPT_ENCODING, CONTENT_ENCODING, CONTENT_LENGTH, CONTENT_TYPE, VARY};
use http::{HeaderMap, HeaderValue, Request, Response, StatusCode, Version};
use http_body_util::{BodyExt as _, Full, LengthLimitError, Limited};
use hyper::body::Body;
use serde_json::Value;

pub(crate) const HEADER_LIMIT: usize = 16 * 1024;
const BODY_LIMIT: usize = 32 * 1024 * 1024;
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

pub(crate) fn check_declared_length(headers: &HeaderMap) -> Result<(), StatusCode> {
    let Some(value) = headers.get(CONTENT_LENGTH) else {
        return Ok(());
    };
    let length = value
        .to_str()
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or(StatusCode::BAD_REQUEST)?;
    if length > BODY_LIMIT as u64 {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }
    Ok(())
}

pub(crate) async fn read_body<B>(body: B) -> Result<Bytes, StatusCode>
where
    B: Body + Send,
    B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
{
    let collected = tokio::time::timeout(BODY_DEADLINE, Limited::new(body, BODY_LIMIT).collect())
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

pub(crate) fn json_response(status: StatusCode, value: Value, gzip: bool) -> HttpResponse {
    let Ok(plain) = serde_json::to_vec(&value) else {
        return empty(StatusCode::INTERNAL_SERVER_ERROR);
    };
    let compressed = gzip
        .then(|| tr_codec::gzip::encode(&plain))
        .filter(|bytes| bytes.len() < plain.len());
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
