//! Bounded HTTP fetch with redirects, byte ranges, and startup cookie snapshots.

use http::header::{ACCEPT_ENCODING, CONTENT_ENCODING, CONTENT_LENGTH, COOKIE, LOCATION, RANGE};
use http::{HeaderMap, HeaderValue, Response};
use tr_codec::{BoundedBody, gzip};

use super::http_caps::ResponseKind;
use super::http_client::{HttpClient, is_redirect};
pub(super) use super::http_cookies::cookie_header;
pub use super::http_cookies::{CookieEntry, parse_cookies_txt};
use super::http_pool::KeepAlive;
use super::ssrf::AllowedUrl;
use crate::error::EngineError;
use crate::seams::PrivacyProfile;
use crate::spawner::DnsProcPool;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteRange {
    pub start: u64,
    pub end_inclusive: u64,
}

pub struct FetchOptions<'a> {
    pub url: &'a str,
    pub headers: HeaderMap,
    pub range: Option<ByteRange>,
    pub cookies: &'a [CookieEntry],
    pub profile: PrivacyProfile,
    pub now_unix: i64,
}

pub async fn fetch(
    client: &HttpClient<'_>,
    pool: &mut DnsProcPool,
    options: FetchOptions<'_>,
) -> Result<Response<BoundedBody>, EngineError> {
    fetch_kind(client, pool, options, ResponseKind::General).await
}

/// Downloads a blocklist (cap 256 MiB) and writes the body to `path`.
pub async fn fetch_kind(
    client: &HttpClient<'_>,
    pool: &mut DnsProcPool,
    options: FetchOptions<'_>,
    kind: ResponseKind,
) -> Result<Response<BoundedBody>, EngineError> {
    let (mut current, headers, range_request) = prepare(options)?;
    let mut redirects = 0;
    loop {
        let response = client
            .get_kind(pool, &current, headers.clone(), redirects > 0, kind)
            .await?;
        if !is_redirect(response.status()) {
            return decode_body(response, range_request);
        }
        let next = next_hop(client, &current, response.headers(), redirects)?;
        redirects += 1;
        current = next;
    }
}

fn decode_body(
    response: Response<BoundedBody>,
    range_request: bool,
) -> Result<Response<BoundedBody>, EngineError> {
    let (mut parts, body) = response.into_parts();
    if let Some(value) = parts.headers.get(CONTENT_ENCODING) {
        if value.as_bytes().eq_ignore_ascii_case(b"gzip") && !range_request {
            let decoded = gzip::decode_http(body.as_slice())?;
            parts.headers.remove(CONTENT_ENCODING);
            parts.headers.remove(CONTENT_LENGTH);
            return Ok(Response::from_parts(parts, decoded));
        }
        if !value.as_bytes().eq_ignore_ascii_case(b"identity") {
            return Err(invalid("unsupported HTTP content encoding"));
        }
    }
    Ok(Response::from_parts(parts, body))
}

pub(super) fn redirect_url(
    current: &AllowedUrl,
    location: &str,
) -> Result<AllowedUrl, EngineError> {
    let location = location.trim_ascii();
    let base = current.as_url();
    let before_path = location.split(['/', '?', '#']).next().unwrap_or_default();
    if before_path.contains(':') {
        return AllowedUrl::parse(location);
    }
    if location.starts_with("//") {
        return AllowedUrl::parse(&format!("{}:{location}", base.scheme));
    }

    let origin = format!("{}://{}", base.scheme, base.authority);
    let target = location
        .split_once('#')
        .map_or(location, |(target, _)| target);
    let (path, query) = target
        .split_once('?')
        .map_or((target, None), |(p, q)| (p, Some(q)));
    if path.is_empty() {
        let suffix = query
            .or((!base.query.is_empty()).then_some(base.query.as_str()))
            .map_or_else(String::new, |query| format!("?{query}"));
        return AllowedUrl::parse(&format!("{origin}{}{suffix}", base.path));
    }

    let merged = if path.starts_with('/') {
        path.to_owned()
    } else {
        let parent = base.path.rsplit_once('/').map_or("", |(parent, _)| parent);
        format!("{parent}/{path}")
    };
    let mut segments = Vec::new();
    for component in merged.split('/').skip(1) {
        match component {
            "." => {}
            ".." => {
                segments.pop();
            }
            component => segments.push(component),
        }
    }
    let mut normalized = format!("/{}", segments.join("/"));
    if (merged.ends_with("/.") || merged.ends_with("/..")) && !normalized.ends_with('/') {
        normalized.push('/');
    }
    if let Some(query) = query {
        normalized.push('?');
        normalized.push_str(query);
    }
    AllowedUrl::parse(&format!("{origin}{normalized}"))
}

fn invalid(reason: &str) -> EngineError {
    EngineError::InvalidUrl(reason.into())
}

#[cfg(test)]
#[path = "http_fetch_tests.rs"]
mod tests;
