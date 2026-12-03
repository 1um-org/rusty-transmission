//! Netscape cookie snapshot parsing and `Cookie` header matching.

use http::HeaderValue;

use super::ssrf::AllowedUrl;
use crate::seams::PrivacyProfile;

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
