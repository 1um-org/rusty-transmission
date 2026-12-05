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
