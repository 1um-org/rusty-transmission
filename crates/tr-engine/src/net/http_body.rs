//! Bounded response-body collection in memory, or streaming to disk for large downloads.

use std::fs::File;
use std::io::{self, ErrorKind, Write};
use std::path::Path;

use bytes::Bytes;
use http::StatusCode;
use http::header::CONTENT_LENGTH;
use http::{HeaderMap, Response};
use http_body_util::BodyExt;
use hyper::body::{Body, Incoming};
use tr_codec::{BoundedBody, CodecError};

use super::http_caps::ResponseKind;
use crate::error::EngineError;

pub(super) const CHUNK_LIMIT: usize = 4 * 1024 * 1024;
/// Disk writes happen in pieces of this size so no single write blocks the reactor for long.
const STREAM_CHUNK: usize = 64 * 1024;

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

/// Streams a successful response body into `path`; the body is the number of bytes written.
/// Other statuses write nothing. Over-cap or failed downloads leave no partial file behind.
pub(super) async fn stream_response(
    response: Response<Incoming>,
    path: &Path,
    cap: usize,
) -> Result<Response<u64>, EngineError> {
    let (parts, body) = response.into_parts();
    if !parts.status.is_success() {
        return Ok(Response::from_parts(parts, 0));
    }
    if declared_too_large(&parts.headers, cap) {
        return Err(too_large(cap).into());
    }
    let written = stream_to_file(body, path, cap).await?;
    Ok(Response::from_parts(parts, written))
}

pub(super) async fn stream_to_file<B>(
    mut body: B,
    path: &Path,
    cap: usize,
) -> Result<u64, EngineError>
where
    B: Body<Data = Bytes> + Unpin,
    B::Error: ToString,
{
    let mut file = File::create(path)?;
    let mut written = 0usize;
    let result = async {
        while let Some(frame) = body.frame().await {
            if let Ok(bytes) = frame.map_err(invalid_data)?.into_data() {
                written = written
                    .checked_add(bytes.len())
                    .filter(|total| *total <= cap)
                    .ok_or_else(|| too_large(cap))?;
                for chunk in bytes.chunks(STREAM_CHUNK) {
                    file.write_all(chunk)?;
                }
            }
        }
        file.flush()?;
        Ok::<(), EngineError>(())
    }
    .await;
    drop(file);
    if let Err(error) = result {
        let _ = std::fs::remove_file(path);
        return Err(error);
    }
    Ok(written as u64)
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
