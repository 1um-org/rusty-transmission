//! URL, direct endpoint, and redirect policy for outbound HTTP requests.

use std::net::{IpAddr, SocketAddr};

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
const fn v6(prefix: u16, prefix_len: u8) -> IpCidr {
    IpCidr {
        addr: CodecIp::V6(((prefix as u128) << 112).to_be_bytes()),
        prefix_len,
    }
}

const fn v6_32(hi: u16, lo: u16) -> IpCidr {
    IpCidr {
        addr: CodecIp::V6((((hi as u128) << 112) | ((lo as u128) << 96)).to_be_bytes()),
        prefix_len: 32,
    }
}

const LOCAL_NETWORKS: [IpCidr; 8] = [
    v4([0, 0, 0, 0], 8),
    v4([169, 254, 0, 0], 16),
    v4([224, 0, 0, 0], 4),
    v4([240, 0, 0, 0], 4),
    v4([255, 255, 255, 255], 32),
    v6_32(0x2001, 0x0db8),
    v6(0xfe80, 10),
    v6(0xff00, 8),
];
const PRIVATE_NETWORKS: [IpCidr; 6] = [
    v4([10, 0, 0, 0], 8),
    v4([172, 16, 0, 0], 12),
    v4([192, 168, 0, 0], 16),
    v4([127, 0, 0, 0], 8),
    v4([100, 64, 0, 0], 10),
    v6(0xfc00, 7),
];

/// A validated HTTP(S) URL. Resolve once, check each result, and dial the selected address directly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllowedUrl(Url);

impl AllowedUrl {
    pub fn parse(input: &str) -> Result<Self, EngineError> {
        if !input.bytes().all(valid_url_byte) {
            return Err(EngineError::InvalidUrl("invalid URL character".into()));
        }
        let url = Url::parse_endpoint(input)
            .map_err(|error| EngineError::InvalidUrl(error.to_string()))?;
        if !matches!(url.scheme.as_str(), "http" | "https") || !valid_authority(&url) {
            return Err(EngineError::InvalidUrl(
                "expected an HTTP(S) URL with a valid host and port".into(),
            ));
        }
        Ok(Self(url))
    }

    pub fn as_url(&self) -> &Url {
        &self.0
    }

    pub fn literal_socket_addr(&self) -> Option<SocketAddr> {
        Some(SocketAddr::new(
            self.0.host_wo_brackets.parse().ok()?,
            self.0.port,
        ))
    }

    fn same_origin(&self, other: &Self) -> bool {
        let (left, right) = (&self.0, &other.0);
        left.scheme == right.scheme
            && left.port == right.port
            && (left
                .host_wo_brackets
                .eq_ignore_ascii_case(&right.host_wo_brackets)
                || self
                    .literal_socket_addr()
                    .is_some_and(|addr| Some(addr) == other.literal_socket_addr()))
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
        url.host
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".-_".contains(&byte))
    };
    let port_ok = url.authority.strip_prefix(&url.host).is_some_and(|tail| {
        tail.is_empty()
            || tail.strip_prefix(':').is_some_and(|port| {
                !port.is_empty() && port.bytes().all(|byte| byte.is_ascii_digit())
            })
    });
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
        for origin in raw
            .split(',')
            .map(str::trim)
            .filter(|origin| !origin.is_empty())
        {
            let origin = AllowedUrl::parse(origin)?;
            let url = origin.as_url();
            if !matches!(url.path.as_str(), "" | "/") || url.full.contains(['?', '#']) {
                return Err(EngineError::InvalidUrl(
                    "redirect exception must be a bare origin".into(),
                ));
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
        self.check_endpoint(addr, false)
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
        self.check_endpoint(addr, self.origin_allowed(to))
    }

    fn origin_allowed(&self, to: &AllowedUrl) -> bool {
        self.redirect_origins
            .iter()
            .any(|origin| origin.same_origin(to))
    }

    fn check_endpoint(&self, addr: SocketAddr, approved_origin: bool) -> Result<(), EngineError> {
        if self.allow_any {
            return Ok(());
        }
        let ip = addr.ip().to_canonical();
        if (ip.is_loopback() || ip.is_unspecified()) && addr.port() == self.rpc_port {
            return Err(blocked("fetch targets the local RPC service"));
        }
        let codec_ip = match ip {
            IpAddr::V4(address) => CodecIp::V4(address.octets()),
            IpAddr::V6(address) => CodecIp::V6(address.octets()),
        };
        if ip.is_unspecified()
            || LOCAL_NETWORKS
                .iter()
                .any(|network| network.contains(codec_ip))
        {
            return Err(blocked(
                "fetch targets a non-routable local or multicast address",
            ));
        }
        if !self.allow_private
            && !approved_origin
            && (ip.is_loopback()
                || PRIVATE_NETWORKS
                    .iter()
                    .any(|network| network.contains(codec_ip)))
        {
            return Err(blocked("fetch targets a private address"));
        }
        Ok(())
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
