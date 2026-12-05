//! Bounded response-body collection in memory.

use std::io::{self, ErrorKind};

use http::StatusCode;
use http::header::CONTENT_LENGTH;
use http::{HeaderMap, Response};
use http_body_util::BodyExt;
use hyper::body::Incoming;
use tr_codec::{BoundedBody, CodecError};

use super::http_caps::ResponseKind;
use crate::error::EngineError;

pub(super) const CHUNK_LIMIT: usize = 4 * 1024 * 1024;

fn declared_too_large(headers: &HeaderMap, cap: usize) -> bool {
    headers
        .get(CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
        .is_some_and(|len| len > cap as u64)
}

pub(super) async fn collect_response(
    response: Response<Incoming>,
    kind: ResponseKind,
) -> Result<Response<BoundedBody>, EngineError> {
    let (parts, mut body) = response.into_parts();
    let mut data = Vec::new();
    if kind == ResponseKind::Webseed && parts.status == StatusCode::OK {
        return Err(invalid_data("webseed ignored the range request (HTTP 200)"));
    }
    if !is_redirect(parts.status) {
        if declared_too_large(&parts.headers, kind.cap()) {
            return Err(too_large(kind.cap()).into());
        }
        while let Some(frame) = body.frame().await {
            if let Ok(bytes) = frame.map_err(invalid_data)?.into_data() {
                for chunk in bytes.chunks(CHUNK_LIMIT) {
                    append_capped(&mut data, chunk, kind.cap())?;
                }
            }
        }
    }
    Ok(Response::from_parts(parts, kind.body(data)?))
}

#[cfg(test)]
pub(super) fn append_body(data: &mut Vec<u8>, bytes: &[u8]) -> Result<(), CodecError> {
    append_capped(data, bytes, BoundedBody::MAX_HTTP_BODY)
}

pub(super) fn append_capped(
    data: &mut Vec<u8>,
    bytes: &[u8],
    cap: usize,
) -> Result<(), CodecError> {
    if bytes.len() > cap.saturating_sub(data.len()) {
        return Err(too_large(cap));
    }
    let size = data.len() + bytes.len();
    if size > data.capacity() {
        let capacity = size.max(data.capacity().saturating_mul(2)).min(cap);
        data.try_reserve_exact(capacity - data.len())
            .map_err(|_| too_large(cap))?;
    }
    data.extend_from_slice(bytes);
    Ok(())
}

pub(super) fn too_large(max: usize) -> CodecError {
    CodecError::TooLarge { max }
}

pub(super) fn is_redirect(status: StatusCode) -> bool {
    matches!(status.as_u16(), 301 | 302 | 303 | 307 | 308)
}

pub(super) fn invalid_data(error: impl ToString) -> EngineError {
    io::Error::new(ErrorKind::InvalidData, error.to_string()).into()
}
