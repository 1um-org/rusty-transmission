//! Bounded HTTP fetch with redirects, byte ranges, and startup cookie snapshots.

use http::header::{ACCEPT_ENCODING, CONTENT_ENCODING, CONTENT_LENGTH, COOKIE, LOCATION, RANGE};
use http::{HeaderMap, HeaderValue, Response};
use tr_codec::{BoundedBody, gzip};

use super::http_client::{HttpClient, is_redirect};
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

/// A cookie from the session's Netscape cookie snapshot.
#[derive(Clone, PartialEq, Eq)]
pub struct CookieEntry {
    domain: String,
    subdomains: bool,
    path: String,
    secure: bool,
    expires: i64,
    name: String,
    value: String,
}

pub fn parse_cookies_txt(text: &str) -> Vec<CookieEntry> {
    text.lines().filter_map(parse_cookie).collect()
}

fn parse_cookie(line: &str) -> Option<CookieEntry> {
    let line = line.strip_prefix("#HttpOnly_").unwrap_or(line);
    let mut columns = line.split('\t');
    let domain = columns.next()?.trim_start_matches('.');
    let subdomains = parse_flag(columns.next()?)?;
    let path = columns.next()?;
    let secure = parse_flag(columns.next()?)?;
    let expires = columns.next()?.parse().ok()?;
    let name = columns.next()?;
    let value = columns.next()?;
    if domain.is_empty()
        || domain.starts_with('#')
        || !path.starts_with('/')
        || !domain
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".-_:%".contains(&byte))
        || columns.next().is_some()
        || name.is_empty()
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte))
        || !value.bytes().all(
            |byte| matches!(byte, 0x21 | 0x23..=0x2b | 0x2d..=0x3a | 0x3c..=0x5b | 0x5d..=0x7e),
        )
    {
        return None;
    }
    Some(CookieEntry {
        domain: domain.to_ascii_lowercase(),
        subdomains,
        path: path.into(),
        secure,
        expires,
        name: name.into(),
        value: value.into(),
    })
}

fn parse_flag(text: &str) -> Option<bool> {
    match text {
        "TRUE" => Some(true),
        "FALSE" => Some(false),
        _ => None,
    }
}

pub(super) fn cookie_header(
    entries: &[CookieEntry],
    url: &AllowedUrl,
    profile: PrivacyProfile,
    now: i64,
) -> Option<HeaderValue> {
    if profile.is_strict() {
        return None;
    }
    let url = url.as_url();
    let host = url.host_wo_brackets.to_ascii_lowercase();
    let path = if url.path.is_empty() { "/" } else { &url.path };
    let cookies = entries
        .iter()
        .filter(|cookie| {
            let host_matches = host == cookie.domain
                || (cookie.subdomains
                    && host
                        .strip_suffix(&cookie.domain)
                        .is_some_and(|prefix| prefix.ends_with('.')));
            let path_matches = path.strip_prefix(&cookie.path).is_some_and(|suffix| {
                suffix.is_empty() || suffix.starts_with('/') || cookie.path.ends_with('/')
            });
            host_matches
                && path_matches
                && (!cookie.secure || url.scheme == "https")
                && (cookie.expires == 0 || cookie.expires > now)
        })
        .map(|cookie| format!("{}={}", cookie.name, cookie.value))
        .collect::<Vec<_>>()
        .join("; ");
    (!cookies.is_empty())
        .then(|| cookies.parse().ok())
        .flatten()
}

pub async fn fetch(
    client: &HttpClient<'_>,
    pool: &mut DnsProcPool,
    options: FetchOptions<'_>,
) -> Result<Response<BoundedBody>, EngineError> {
    let mut current = AllowedUrl::parse(options.url)?;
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

    let mut redirects = 0;
    loop {
        let response = client
            .get(pool, &current, headers.clone(), redirects > 0)
            .await?;
        if !is_redirect(response.status()) {
            return decode_body(response, range_request);
        }
        let location = response
            .headers()
            .get(LOCATION)
            .ok_or_else(|| invalid("redirect is missing Location"))?
            .to_str()
            .map_err(|_| invalid("invalid redirect Location"))?;
        let next = redirect_url(&current, location)?;
        client.policy.check_redirect(&current, &next, redirects)?;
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
