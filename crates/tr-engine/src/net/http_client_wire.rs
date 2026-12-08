//! Request construction, multi-address connect, and a single exchange over a fresh stream.

use std::io::{self, ErrorKind};
use std::net::SocketAddr;

use bytes::Bytes;
use http::header::{ACCEPT, HOST, USER_AGENT};
use http::{HeaderMap, HeaderValue, Request, Response};
use http_body_util::Empty;
use tr_codec::BoundedBody;

use super::{Transport, USER_AGENT_VALUE};
use crate::error::EngineError;
use crate::net::bind::{BindAddresses, connect_tcp};
use crate::net::http_body::{collect_response, invalid_data};
use crate::net::http_caps::ResponseKind;
use crate::net::http_pool::Live;
use crate::net::ssrf::{AllowedUrl, sanitize_fetch_headers};

/// Tries each address in resolver order; the last error is returned only if all fail.
pub(in crate::net) async fn connect_any(
    addresses: Vec<SocketAddr>,
    bind: Option<BindAddresses>,
) -> Result<tokio::net::TcpStream, EngineError> {
    let mut last = None;
    for address in addresses {
        match connect_tcp(address, bind).await {
            Ok(stream) => return Ok(stream),
            Err(error) => last = Some(error),
        }
    }
    Err(last.unwrap_or_else(|| io::Error::new(ErrorKind::NotFound, "no HTTP address").into()))
}

pub(in crate::net) fn build_request(
    url: &AllowedUrl,
    mut headers: HeaderMap,
    redirected: bool,
) -> Result<Request<Empty<Bytes>>, EngineError> {
    let url = url.as_url();
    let mut resource = if url.path.is_empty() {
        "/".to_owned()
    } else {
        url.path.clone()
    };
    if !url.query.is_empty() {
        resource.push('?');
        resource.push_str(&url.query);
    }
    sanitize_fetch_headers(&mut headers, redirected);
    headers.insert(HOST, url.authority.parse().map_err(invalid_data)?);
    if !headers.contains_key(USER_AGENT) {
        headers.insert(USER_AGENT, HeaderValue::from_static(USER_AGENT_VALUE));
    }
    if !headers.contains_key(ACCEPT) {
        headers.insert(ACCEPT, HeaderValue::from_static("*/*"));
    }
    let mut request = Request::get(resource)
        .body(Empty::new())
        .map_err(invalid_data)?;
    *request.headers_mut() = headers;
    Ok(request)
}

pub(in crate::net) async fn exchange(
    stream: Transport,
    request: Request<Empty<Bytes>>,
    kind: ResponseKind,
) -> Result<Response<BoundedBody>, EngineError> {
    Live::open(stream)
        .await?
        .request(request, |response| collect_response(response, kind))
        .await
}
