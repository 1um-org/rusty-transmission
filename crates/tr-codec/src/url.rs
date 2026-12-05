use core::fmt::Write as _;

use crate::CodecError;
use crate::ip::{parse_ip, parse_ipv6};
use crate::psl::registrable_domain;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Url {
    pub scheme: String,
    pub authority: String,
    pub host: String,
    pub host_wo_brackets: String,
    pub sitename: String,
    pub path: String,
    pub query: String,
    pub fragment: String,
    pub full: String,
    pub port: u16,
}

fn inv(msg: &'static str) -> CodecError {
    CodecError::Invalid(msg.into())
}

fn default_port(scheme: &str) -> Result<u16, CodecError> {
    match scheme {
        "ftp" => Ok(21),
        "http" | "udp" => Ok(80),
        "https" => Ok(443),
        "sftp" => Ok(22),
        _ => Err(inv("unknown URL scheme")),
    }
}

fn parse_port_prefix(port_s: &str) -> Result<u16, CodecError> {
    let end = port_s
        .bytes()
        .position(|b| !b.is_ascii_digit())
        .unwrap_or(port_s.len());
    let digits = port_s.get(..end).unwrap_or_default();
    let port = digits.parse::<u16>().map_err(|_| inv("invalid URL port"))?;
    (port != 0)
        .then_some(port)
        .ok_or_else(|| inv("invalid URL port"))
}

fn parse_authority<'a>(authority: &'a str, scheme: &str) -> Result<(&'a str, u16), CodecError> {
    let (host, remain) = if authority.starts_with('[') {
        let Some(end) = authority.find(']') else {
            return Err(inv("unclosed IPv6 bracket"));
        };
        (
            authority.get(..end + 1).unwrap_or_default(),
            authority.get(end + 1..).unwrap_or_default(),
        )
    } else if authority.bytes().filter(|&b| b == b':').count() > 1 {
        (authority, "")
    } else if let Some(colon) = authority.find(':') {
        (
            authority.get(..colon).unwrap_or_default(),
            authority.get(colon..).unwrap_or_default(),
        )
    } else {
        (authority, "")
    };

    let port = if remain.is_empty() {
        default_port(scheme)?
    } else if let Some(port_s) = remain.strip_prefix(':') {
        parse_port_prefix(port_s)?
    } else {
        return Err(inv("invalid URL authority"));
    };
    Ok((host, port))
}

fn get_site_name(host: &str) -> &str {
    if host.is_empty() {
        return "";
    }
    let is_bracketed_v6 = host
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .is_some_and(|inner| parse_ipv6(inner).is_ok());
    if is_bracketed_v6 || parse_ip(host).is_ok() {
        return host;
    }
    let reg = registrable_domain(host).unwrap_or(host);
    reg.split('.').next().unwrap_or(reg)
}

impl Url {
    pub fn parse(url: &str) -> Result<Self, CodecError> {
        let url =
            url.trim_matches(|c: char| matches!(c, ' ' | '\t' | '\n' | '\x0b' | '\x0c' | '\r'));
        let full = url.to_owned();
        if let Some(q) = url.strip_prefix("magnet:?") {
            return Ok(Self {
                scheme: "magnet".into(),
                query: q.into(),
                full,
                ..Self::default()
            });
        }
        if url.is_empty() || !url.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(inv("invalid URL"));
        }

        let (scheme, mut rest) = url.split_once(':').unwrap_or((url, ""));
        if scheme.is_empty() {
            return Err(inv("empty URL scheme"));
        }

        let (mut authority, mut host, mut port) = ("", "", 0);
        if let Some(after_slashes) = rest.strip_prefix("//") {
            let auth_end = after_slashes
                .find(['/', '?', '#'])
                .unwrap_or(after_slashes.len());
            authority = after_slashes.get(..auth_end).unwrap_or_default();
            rest = after_slashes.get(auth_end..).unwrap_or_default();
            (host, port) = parse_authority(authority, scheme)?;
        }

        let host_wo_brackets = host
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or(host);
        let sitename = get_site_name(host);
        let (before_frag, fragment) = rest.split_once('#').unwrap_or((rest, ""));
        let (path, query) = before_frag.split_once('?').unwrap_or((before_frag, ""));

        Ok(Self {
            scheme: scheme.into(),
            authority: authority.into(),
            host: host.into(),
            host_wo_brackets: host_wo_brackets.into(),
            sitename: sitename.into(),
            path: path.into(),
            query: query.into(),
            fragment: fragment.into(),
            full,
            port,
        })
    }

    pub fn parse_tracker(url: &str) -> Result<Self, CodecError> {
        let parsed = Self::parse(url)?;
        if parsed.host.is_empty() || !matches!(parsed.scheme.as_str(), "http" | "https" | "udp") {
            return Err(inv("invalid tracker URL"));
        }
        Ok(parsed)
    }

    pub fn query_entries(&self) -> Vec<(&str, &str)> {
        query_entries(&self.query)
    }
}

pub fn parse_tracker(url: &str) -> Result<Url, CodecError> {
    Url::parse_tracker(url)
}

pub fn is_valid(url: &str) -> bool {
    Url::parse(url).is_ok_and(|u| {
        !u.host.is_empty() && matches!(u.scheme.as_str(), "http" | "https" | "ftp" | "sftp" | "udp")
    })
}

pub fn is_valid_tracker(url: &str) -> bool {
    Url::parse_tracker(url).is_ok()
}

pub fn tracker_log_name(url: &str) -> String {
    if let Ok(p) = Url::parse(url)
        && !p.host.is_empty()
        && !p.authority.contains('@')
    {
        return format!("{}://{}:{}", p.scheme, p.host, p.port);
    }

    let clean: String = url
        .chars()
        .filter(|&c| !((c as u32) < 0x20 || (c as u32) == 0x7f))
        .collect();
    let clean = clean.trim_matches(' ');
    let Some((raw_scheme, rest)) = clean.split_once("://") else {
        return "<redacted-url>".into();
    };
    let scheme = raw_scheme.trim_start_matches(|c: char| !c.is_ascii_alphabetic());
    if scheme.is_empty()
        || !scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
    {
        return "<redacted-url>".into();
    }

    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let authority = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    if !valid_log_authority(authority) {
        return format!("{scheme}://<redacted>");
    }
    format!("{scheme}://{authority}")
}

fn valid_log_authority(auth: &str) -> bool {
    let port_ok = |p: &str| (1..=5).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit());
    if let Some(rest) = auth.strip_prefix('[') {
        let Some((inner, tail)) = rest.split_once(']') else {
            return false;
        };
        return parse_ipv6(inner).is_ok()
            && (tail.is_empty() || tail.strip_prefix(':').is_some_and(port_ok));
    }
    if auth.contains(['[', ']']) {
        return false;
    }
    let (host, port) = auth
        .split_once(':')
        .map_or((auth, None), |(h, p)| (h, Some(p)));
    let host_ok = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-');
    !host.is_empty() && host.bytes().all(host_ok) && port.is_none_or(port_ok)
}

pub fn query_entries(query: &str) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    let mut rest = query;
    while !rest.is_empty() {
        let (entry, tail) = rest.split_once('&').unwrap_or((rest, ""));
        rest = tail;
        out.push(entry.split_once('=').unwrap_or((entry, "")));
    }
    out
}

pub fn percent_decode(input: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len());
    let mut bytes = input.as_bytes();
    while let Some((&first, rest)) = bytes.split_first() {
        if first == b'%'
            && let Some((&hi, after_hi)) = rest.split_first()
            && let Some((&lo, after_lo)) = after_hi.split_first()
            && let (Some(h), Some(l)) = (char::from(hi).to_digit(16), char::from(lo).to_digit(16))
            && let Ok(byte) = u8::try_from((h << 4) | l)
        {
            out.push(byte);
            bytes = after_lo;
            continue;
        }
        out.push(first);
        bytes = rest;
    }
    out
}

pub fn percent_encode(input: &[u8], escape_reserved: bool) -> String {
    let mut out = String::with_capacity(input.len());
    for &b in input {
        let unreserved = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~');
        let reserved = b"!*'();:@&=+$,/?%#[]".contains(&b);
        if unreserved || (!escape_reserved && reserved) {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::tracker_log_name;

    #[test]
    fn tracker_log_name_drops_path_tail_and_cleans_scheme() {
        let out = tracker_log_name("https://u:p@t.test:8080/secretpasskey/announce?passkey=x");
        assert_eq!(out, "https://t.test:8080");
        assert!(!out.contains("secret") && !out.contains("passkey"));
        for (input, want) in [
            ("https://u:p/ass@t.test/k", "https://<redacted>"),
            ("https://user:p/a?ss@t.test/announce", "https://<redacted>"),
            ("https://t.test/a?k=1@secret", "https://t.test:443"),
            ("'https://t.test/a?k=1@secret", "https://t.test"),
            ("https://u:p@host/a@b", "https://host"),
            ("https://user:123@t.test/announce", "https://t.test"),
            ("'https://u:p@t.test/secret", "https://t.test"),
            ("https://u:p@[::1]:8080/a@b", "https://[::1]:8080"),
            ("https://[::1/a@b", "https://<redacted>"),
            ("123://t.test/secret", "<redacted-url>"),
            ("bad scheme://t.test/secret", "<redacted-url>"),
        ] {
            assert_eq!(tracker_log_name(input), want, "{input}");
        }
    }
}
