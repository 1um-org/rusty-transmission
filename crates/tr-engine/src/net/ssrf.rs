//! URL, direct endpoint, and redirect policy for outbound HTTP requests.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use http::HeaderMap;
use http::header::{AUTHORIZATION, COOKIE, REFERER};
use tr_codec::ip::{IpAddr as CodecIp, IpCidr};
use tr_codec::url::Url;

use crate::error::EngineError;
use crate::seams::{EnvMode, PrivacyProfile};

pub const MAX_REDIRECTS: usize = 10;

const fn v4(octets: [u8; 4], prefix_len: u8) -> IpCidr {
    IpCidr {
        addr: CodecIp::V4(octets),
        prefix_len,
    }
}

const fn v6(hi: u16, lo: u16, prefix_len: u8) -> IpCidr {
    let bits = ((hi as u128) << 112) | ((lo as u128) << 96);
    IpCidr {
        addr: CodecIp::V6(bits.to_be_bytes()),
        prefix_len,
    }
}

const LOCAL_NETWORKS: [IpCidr; 8] = [
    v4([0, 0, 0, 0], 8),
    v4([169, 254, 0, 0], 16),
    v4([224, 0, 0, 0], 4),
    v4([240, 0, 0, 0], 4),
    v4([255, 255, 255, 255], 32),
    v6(0x2001, 0x0db8, 32),
    v6(0xfe80, 0, 10),
    v6(0xff00, 0, 8),
];
const PRIVATE_NETWORKS: [IpCidr; 6] = [
    v4([10, 0, 0, 0], 8),
    v4([172, 16, 0, 0], 12),
    v4([192, 168, 0, 0], 16),
    v4([127, 0, 0, 0], 8),
    v4([100, 64, 0, 0], 10),
    v6(0xfc00, 0, 7),
];

/// A validated HTTP(S) URL. Resolve once, check each result, and dial the selected address directly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllowedUrl(Url);

impl AllowedUrl {
    pub fn parse(input: &str) -> Result<Self, EngineError> {
        if !input.bytes().all(valid_url_byte) {
            return Err(invalid_url("invalid URL character"));
        }
        let url = Url::parse_endpoint(input).map_err(|e| invalid_url(e.to_string()))?;
        if !matches!(url.scheme.as_str(), "http" | "https") || !valid_authority(&url) {
            let msg = "expected an HTTP(S) URL with a valid host and port";
            return Err(invalid_url(msg));
        }
        Ok(Self(url))
    }

    pub fn as_url(&self) -> &Url {
        &self.0
    }

    pub fn literal_socket_addr(&self) -> Option<SocketAddr> {
        let ip: IpAddr = self.0.host_wo_brackets.parse().ok()?;
        Some(SocketAddr::new(ip.to_canonical(), self.0.port))
    }

    fn same_origin(&self, other: &Self) -> bool {
        let (l, r) = (&self.0, &other.0);
        let (lh, rh) = (&l.host_wo_brackets, &r.host_wo_brackets);
        let lit = self.literal_socket_addr();
        let same_ip = lit.is_some() && lit == other.literal_socket_addr();
        l.scheme == r.scheme && l.port == r.port && (lh.eq_ignore_ascii_case(rh) || same_ip)
    }
}

fn valid_url_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"-_.!~*'();/?:@&=+$,<>#%\"{}|\\^[]`".contains(&byte)
}

fn valid_authority(url: &Url) -> bool {
    if url.host_wo_brackets.is_empty() || url.port == 0 {
        return false;
    }
    let host_ok = if url.host.starts_with('[') {
        url.host_wo_brackets.parse::<std::net::Ipv6Addr>().is_ok()
    } else {
        let ok = |b: u8| b.is_ascii_alphanumeric() || b".-_".contains(&b);
        url.host.bytes().all(ok)
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let port_ok = url
        .authority
        .strip_prefix(&url.host)
        .is_some_and(|tail| tail.is_empty() || tail.strip_prefix(':').is_some_and(digits));
    host_ok && port_ok
}

#[derive(Debug, Clone)]
pub struct SsrfPolicy {
    allow_private: bool,
    allow_any: bool,
    rpc_port: u16,
    redirect_origins: Vec<AllowedUrl>,
}

impl SsrfPolicy {
    pub fn new(
        profile: PrivacyProfile,
        allow_private: Option<bool>,
        allow_any: bool,
        rpc_port: u16,
        env: &EnvMode,
    ) -> Result<Self, EngineError> {
        let raw = env.var("TR_ALLOWED_REDIRECT_ORIGINS").unwrap_or_default();
        let mut redirect_origins = Vec::new();
        for origin in raw.split(',').map(str::trim).filter(|o| !o.is_empty()) {
            let origin = AllowedUrl::parse(origin)?;
            let url = origin.as_url();
            if !matches!(url.path.as_str(), "" | "/") || url.full.contains(['?', '#']) {
                return Err(invalid_url("redirect exception must be a bare origin"));
            }
            redirect_origins.push(origin);
        }
        Ok(Self {
            allow_private: allow_private.unwrap_or(!profile.is_strict()),
            allow_any,
            rpc_port,
            redirect_origins,
        })
    }

    pub fn check_target(&self, addr: SocketAddr) -> Result<(), EngineError> {
        self.check_ip(addr.ip(), Some(addr.port()), false)
    }

    /// Zero-DNS policy check for proxied targets whose hostname is resolved by the proxy.
    pub fn check_proxy_host(&self, host: &str, port: u16) -> Result<(), EngineError> {
        if self.allow_any {
            return Ok(());
        }
        let raw = host
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or(host);
        if let Ok(ip) = raw.parse::<IpAddr>() {
            return self.check_ip(ip, Some(port), false);
        }
        let name = raw.trim_end_matches('.').to_ascii_lowercase();
        let is_local = host_matches(&name, LOCAL_EXACT, LOCAL_SFX);
        if is_local && port == self.rpc_port {
            return Err(blocked("fetch targets the local RPC service"));
        }
        if name.is_empty()
            || name.parse::<IpAddr>().is_ok()
            || host_matches(&name, IMDS_EXACT, IMDS_SFX)
            || (!self.allow_private && is_local)
            || is_inet_aton_ipv4(&name)
        {
            return Err(blocked("proxy fetch targets a restricted host"));
        }
        Ok(())
    }

    /// Checks redirect count and downgrade policy before resolving or connecting to the new URL.
    pub fn check_redirect(
        &self,
        from: &AllowedUrl,
        to: &AllowedUrl,
        redirects_followed: usize,
    ) -> Result<(), EngineError> {
        if redirects_followed >= MAX_REDIRECTS {
            return Err(blocked("redirect limit exceeded"));
        }
        if from.0.scheme == "https" && to.0.scheme == "http" && !self.origin_allowed(to) {
            return Err(blocked("HTTPS redirect would downgrade to HTTP"));
        }
        Ok(())
    }

    pub fn check_redirect_target(
        &self,
        to: &AllowedUrl,
        addr: SocketAddr,
    ) -> Result<(), EngineError> {
        self.check_ip(addr.ip(), Some(addr.port()), self.origin_allowed(to))
    }

    fn origin_allowed(&self, to: &AllowedUrl) -> bool {
        self.redirect_origins.iter().any(|o| o.same_origin(to))
    }

    fn check_ip(&self, ip: IpAddr, port: Option<u16>, ok: bool) -> Result<(), EngineError> {
        if self.allow_any {
            return Ok(());
        }
        let ip = ip.to_canonical();
        if let IpAddr::V6(v6) = ip {
            let v4_from = |hi: u16, lo: u16| {
                let ([a, b], [c, d]) = (hi.to_be_bytes(), lo.to_be_bytes());
                self.check_ip(IpAddr::V4(Ipv4Addr::new(a, b, c, d)), port, ok)
            };
            match v6.segments() {
                [0x0064, 0xff9b, 0, 0, 0, 0, hi, lo] | [0x2002, hi, lo, ..] => v4_from(hi, lo)?,
                [0x0064, 0xff9b, 0x0001, s3, s4, s5, hi, lo] => {
                    if [s3, s4, s5] != [0; 3] {
                        return Err(blocked("fetch targets an unsupported local NAT64 prefix"));
                    }
                    v4_from(hi, lo)?;
                    if !self.allow_private && !ok {
                        return Err(blocked("fetch targets a private address"));
                    }
                }
                [0, 0, 0, 0, 0, 0, hi, lo] if !(hi == 0 && lo <= 1) => v4_from(hi, lo)?,
                _ => {}
            }
        }
        if (ip.is_loopback() || ip.is_unspecified()) && port == Some(self.rpc_port) {
            return Err(blocked("fetch targets the local RPC service"));
        }
        let codec_ip = match ip {
            IpAddr::V4(address) => CodecIp::V4(address.octets()),
            IpAddr::V6(address) => CodecIp::V6(address.octets()),
        };
        let in_list = |nets: &[IpCidr]| nets.iter().any(|net| net.contains(codec_ip));
        if ip.is_unspecified() || in_list(&LOCAL_NETWORKS) {
            let msg = "fetch targets a non-routable local or multicast address";
            return Err(blocked(msg));
        }
        if !self.allow_private && !ok && (ip.is_loopback() || in_list(&PRIVATE_NETWORKS)) {
            return Err(blocked("fetch targets a private address"));
        }
        Ok(())
    }
}

const IMDS_EXACT: &str = "metadata|metadata.google.internal|metadata.goog|\
    instance-data|instance-data.ec2.internal|metadata.tencentyun.com";
const IMDS_SFX: &str = ".metadata.google.internal|.metadata.goog";
const LOCAL_EXACT: &str = "localhost|localhost.localdomain|ip6-localhost|ip6-loopback";
const LOCAL_SFX: &str = ".localhost|.localhost.localdomain";

fn host_matches(host: &str, exact: &str, sfx: &str) -> bool {
    exact.split('|').any(|n| host == n) || sfx.split('|').any(|s| host.ends_with(s))
}

fn parse_aton_part(part: &str) -> Option<u32> {
    if let Some(hex) = part.strip_prefix("0x") {
        return (!hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()))
            .then(|| u32::from_str_radix(hex, 16).ok())?;
    }
    if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    (part.len() > 1 && part.starts_with('0'))
        .then(|| u32::from_str_radix(part, 8).ok())
        .flatten()
        .or_else(|| part.parse().ok())
}

fn is_inet_aton_ipv4(host: &str) -> bool {
    let parsed: Option<Vec<u32>> = host.split('.').take(5).map(parse_aton_part).collect();
    match parsed.as_deref() {
        Some([_]) => true,
        Some([a, b]) => *a <= 0xff && *b <= 0x00ff_ffff,
        Some([a, b, c]) => *a <= 0xff && *b <= 0xff && *c <= 0xffff,
        Some([a, b, c, d]) => *a <= 0xff && *b <= 0xff && *c <= 0xff && *d <= 0xff,
        _ => false,
    }
}

pub fn sanitize_fetch_headers(headers: &mut HeaderMap, redirected: bool) {
    headers.remove(REFERER);
    if redirected {
        headers.remove(COOKIE);
        headers.remove(AUTHORIZATION);
    }
}

fn blocked(reason: &str) -> EngineError {
    EngineError::PrivacyBlocked(reason.into())
}

fn invalid_url(msg: impl Into<String>) -> EngineError {
    EngineError::InvalidUrl(msg.into())
}
