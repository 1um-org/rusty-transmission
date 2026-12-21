//! Bounded HTTP fetch with redirects, byte ranges, and startup cookie snapshots.

use http::header::{ACCEPT_ENCODING, CONTENT_ENCODING, CONTENT_LENGTH, COOKIE, LOCATION, RANGE};
use http::{HeaderMap, HeaderValue, Response};
use tr_codec::{BoundedBody, gzip};

use super::dns::DnsSource;
use super::http_caps::ResponseKind;
use super::http_client::{HttpClient, is_redirect};
pub(super) use super::http_cookies::cookie_header;
pub use super::http_cookies::{CookieEntry, parse_cookies_txt};
use super::http_pool::KeepAlive;
use super::proxy::ProxyScheme;
use super::ssrf::AllowedUrl;
use super::telemetry::NetCounters;
use super::tls::LazyTls;
use crate::error::EngineError;
use crate::seams::{DnsHandle, EnvMode, PrivacyProfile};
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

fn next_hop(
    client: &HttpClient<'_>,
    current: &AllowedUrl,
    headers: &HeaderMap,
    redirects: usize,
) -> Result<AllowedUrl, EngineError> {
    let location = headers
        .get(LOCATION)
        .ok_or_else(|| invalid("redirect is missing Location"))?
        .to_str()
        .map_err(|_| invalid("invalid redirect Location"))?;
    let next = redirect_url(current, location)?;
    client.policy.check_redirect(current, &next, redirects)?;
    Ok(next)
}

fn prepare(options: FetchOptions<'_>) -> Result<(AllowedUrl, HeaderMap, bool), EngineError> {
    let current = AllowedUrl::parse(options.url)?;
    let mut headers = options.headers;
    if let Some(range) = options.range {
        if range.end_inclusive < range.start {
            return Err(invalid("invalid HTTP byte range"));
        }
        let range = format!("bytes={}-{}", range.start, range.end_inclusive);
        headers.insert(
            RANGE,
            range.parse().map_err(|_| invalid("invalid range header"))?,
        );
    }
    let range_request = headers.contains_key(RANGE);
    headers.insert(
        ACCEPT_ENCODING,
        HeaderValue::from_static(if range_request { "identity" } else { "gzip" }),
    );
    if !headers.contains_key(COOKIE)
        && let Some(cookie) =
            cookie_header(options.cookies, &current, options.profile, options.now_unix)
    {
        headers.insert(COOKIE, cookie);
    }
    Ok((current, headers, range_request))
}

/// Like `fetch`, capping the response body for the expected kind.
pub async fn fetch_kind(
    client: &HttpClient<'_>,
    pool: &mut DnsProcPool,
    options: FetchOptions<'_>,
    kind: ResponseKind,
) -> Result<Response<BoundedBody>, EngineError> {
    let (mut dns, mut net) = (DnsSource::Pool(pool), NetCounters::default());
    fetch_inner(client, &mut dns, None, options, kind, None, &mut net).await
}

/// Like `fetch_kind`, reusing idle HTTP/1.1 connections from `idle` when possible.
pub async fn fetch_kind_keepalive(
    client: &HttpClient<'_>,
    pool: &mut DnsProcPool,
    idle: &mut KeepAlive,
    options: FetchOptions<'_>,
    kind: ResponseKind,
) -> Result<Response<BoundedBody>, EngineError> {
    let (mut dns, mut net) = (DnsSource::Pool(pool), NetCounters::default());
    fetch_inner(client, &mut dns, Some(idle), options, kind, None, &mut net).await
}

/// Like `fetch_kind`, lazily building TLS config from `env` only if an HTTPS hop is reached.
pub async fn fetch_kind_lazy(
    client: &HttpClient<'_>,
    pool: &mut DnsProcPool,
    options: FetchOptions<'_>,
    kind: ResponseKind,
    env: &EnvMode,
    lazy_tls: &mut LazyTls,
) -> Result<Response<BoundedBody>, EngineError> {
    let (mut dns, mut net) = (DnsSource::Pool(pool), NetCounters::default());
    let lazy = Some((env, lazy_tls));
    fetch_inner(client, &mut dns, None, options, kind, lazy, &mut net).await
}

/// Like `fetch_kind_lazy`, recording DNS and proxy-connect outcomes into `net`.
pub async fn fetch_kind_lazy_counted(
    client: &HttpClient<'_>,
    pool: &mut DnsProcPool,
    options: FetchOptions<'_>,
    kind: ResponseKind,
    lazy: (&EnvMode, &mut LazyTls),
    net: &mut NetCounters,
) -> Result<Response<BoundedBody>, EngineError> {
    let mut dns = DnsSource::Pool(pool);
    fetch_inner(client, &mut dns, None, options, kind, Some(lazy), net).await
}

/// Like `fetch_kind_lazy_counted`, resolving through a shared TTL-cached `DnsHandle`.
pub async fn fetch_kind_lazy_counted_dns(
    client: &HttpClient<'_>,
    dns: &DnsHandle,
    options: FetchOptions<'_>,
    kind: ResponseKind,
    lazy: (&EnvMode, &mut LazyTls),
    net: &mut NetCounters,
) -> Result<Response<BoundedBody>, EngineError> {
    let mut src = DnsSource::Handle(dns);
    fetch_inner(client, &mut src, None, options, kind, Some(lazy), net).await
}

/// Like `fetch_kind_keepalive`, lazily building TLS config from `env` only on an HTTPS hop.
pub async fn fetch_kind_keepalive_lazy(
    client: &HttpClient<'_>,
    pool: &mut DnsProcPool,
    idle: &mut KeepAlive,
    options: FetchOptions<'_>,
    kind: ResponseKind,
    env: &EnvMode,
    lazy_tls: &mut LazyTls,
) -> Result<Response<BoundedBody>, EngineError> {
    let (mut dns, mut net) = (DnsSource::Pool(pool), NetCounters::default());
    let lazy = Some((env, lazy_tls));
    fetch_inner(client, &mut dns, Some(idle), options, kind, lazy, &mut net).await
}

#[inline(never)]
async fn fetch_inner(
    client: &HttpClient<'_>,
    dns: &mut DnsSource<'_>,
    mut idle: Option<&mut KeepAlive>,
    options: FetchOptions<'_>,
    kind: ResponseKind,
    mut lazy: Option<(&EnvMode, &mut LazyTls)>,
    net: &mut NetCounters,
) -> Result<Response<BoundedBody>, EngineError> {
    let (mut current, headers, range_request) = prepare(options)?;
    let mut redirects = 0;
    loop {
        let needs_tls = current.as_url().scheme == "https"
            || client
                .proxy
                .is_some_and(|p| p.scheme() == ProxyScheme::Https);
        let hop_tls = if client.tls.is_some() {
            client.tls
        } else if needs_tls && let Some((env, slot)) = lazy.as_mut() {
            Some(slot.get_or_load(dns, env).await?)
        } else {
            None
        };
        let hop = HttpClient {
            tls: hop_tls,
            proxy: client.proxy,
            policy: client.policy,
            bind: client.bind,
            ipv6_enabled: client.ipv6_enabled,
            timeout: client.timeout,
        };
        let (hdrs, mode) = (headers.clone(), (redirects > 0, kind));
        let response = match idle.as_deref_mut() {
            Some(idle) => match dns {
                DnsSource::Pool(pool) => {
                    hop.get_keepalive(pool, idle, &current, hdrs, mode.0, mode.1)
                        .await?
                }
                DnsSource::Handle(handle) => {
                    let mut src = DnsSource::Handle(*handle);
                    hop.get_kind_counted_dns(&mut src, &current, hdrs, mode, net)
                        .await?
                }
            },
            None => {
                hop.get_kind_counted_dns(dns, &current, hdrs, mode, net)
                    .await?
            }
        };
        if !is_redirect(response.status()) {
            return decode_body(response, range_request, kind.cap());
        }
        let next = next_hop(client, &current, response.headers(), redirects)?;
        redirects += 1;
        current = next;
    }
}

fn decode_body(
    response: Response<BoundedBody>,
    range_request: bool,
    cap: usize,
) -> Result<Response<BoundedBody>, EngineError> {
    let (mut parts, body) = response.into_parts();
    if let Some(value) = parts.headers.get(CONTENT_ENCODING) {
        if value.as_bytes().eq_ignore_ascii_case(b"gzip") && !range_request {
            let decoded = BoundedBody::new(gzip::decode_capped(body.as_slice(), cap)?, cap)?;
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
    let target = location.split_once('#').map_or(location, |(t, _)| t);
    let (path, query) = target
        .split_once('?')
        .map_or((target, None), |(p, q)| (p, Some(q)));
    if path.is_empty() {
        let q = query.or((!base.query.is_empty()).then_some(base.query.as_str()));
        let suffix = q.map_or_else(String::new, |q| format!("?{q}"));
        return AllowedUrl::parse(&format!("{origin}{}{suffix}", base.path));
    }
    let merged = if path.starts_with('/') {
        path.to_owned()
    } else {
        let parent = base.path.rsplit_once('/').map_or("", |(p, _)| p);
        format!("{parent}/{path}")
    };
    let mut segments = Vec::new();
    for part in merged.split('/').skip(1) {
        match part {
            "." => {}
            ".." => _ = segments.pop(),
            part => segments.push(part),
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
