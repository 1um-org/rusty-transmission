//! Independent TCP address and HTTP Host allowlists.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use http::HeaderMap;
use http::header::HOST;
use http::uri::Authority;
use tr_codec::wildmat;

const V4_PROBES: [IpAddr; 3] = [
    IpAddr::V4(Ipv4Addr::new(198, 51, 100, 1)),
    IpAddr::V4(Ipv4Addr::new(203, 0, 113, 2)),
    IpAddr::V4(Ipv4Addr::new(1, 2, 3, 4)),
];
const V6_PROBES: [IpAddr; 2] = [
    IpAddr::V6(Ipv6Addr::new(0x2001, 0x0db8, 0, 0, 0, 0, 0, 1)),
    IpAddr::V6(Ipv6Addr::new(0x2606, 0x4700, 0x4700, 0, 0, 0, 0, 0x1111)),
];

pub(crate) struct Whitelist(Vec<String>);

impl Whitelist {
    pub(crate) fn parse(text: &str) -> Self {
        Self(
            text.split([',', ';'])
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(str::to_ascii_lowercase)
                .collect(),
        )
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// True when the allowlist admits arbitrary non-local IPv4 or IPv6 addresses.
    pub(crate) fn has_wildcard(&self) -> bool {
        V4_PROBES.iter().all(|&ip| self.allows_ip(ip))
            || V6_PROBES.iter().all(|&ip| self.allows_ip(ip))
    }

    pub(crate) fn allows_ip(&self, address: IpAddr) -> bool {
        match address.to_canonical() {
            IpAddr::V4(v4) => {
                let text = v4.to_string();
                self.matches(&text) || self.matches(&format!("::ffff:{text}"))
            }
            IpAddr::V6(v6) => {
                let segments = v6.segments();
                self.matches(&v6.to_string())
                    || self.matches(&segments.map(|s| format!("{s:x}")).join(":"))
                    || self.matches(&segments.map(|s| format!("{s:04x}")).join(":"))
            }
        }
    }

    pub(super) fn allows_host(&self, headers: &HeaderMap) -> bool {
        let all = headers.get_all(HOST);
        let mut values = all.iter();
        let Some(host) = values
            .next()
            .filter(|_| values.next().is_none())
            .and_then(|value| value.to_str().ok())
        else {
            return false;
        };
        if host.parse::<IpAddr>().is_ok() {
            return true;
        }
        if host.contains('@') {
            return false;
        }
        let Ok(authority) = host.parse::<Authority>() else {
            return false;
        };
        let hostname = authority.host();
        if authority.as_str() != hostname && authority.port_u16().is_none() {
            return false;
        }
        if let Some(ipv6) = hostname
            .strip_prefix('[')
            .and_then(|host| host.strip_suffix(']'))
        {
            return ipv6.parse::<Ipv6Addr>().is_ok();
        }
        hostname.parse::<IpAddr>().is_ok()
            || hostname.eq_ignore_ascii_case("localhost")
            || hostname.eq_ignore_ascii_case("localhost.")
            || self.matches(hostname)
    }

    fn matches(&self, name: &str) -> bool {
        let lower = name.to_ascii_lowercase();
        self.0
            .iter()
            .any(|pattern| wildmat::matches(&lower, pattern))
    }
}

#[cfg(test)]
mod tests {
    use http::{HeaderMap, HeaderValue, header::HOST};

    use super::*;

    #[test]
    fn has_wildcard_catches_probe_bypass_patterns_and_allows_restricted_acls() {
        for wide in [
            "*",
            "*.*.*.*",
            "*.*",
            "**",
            "*:*",
            "::ffff:*",
            "::FFFF:*",
            "::ffff:*.*.*.*",
            "[0-9]*.*",
            "[^a]*",
            "?*",
            "[0-9a-f]*:*",
            "127.0.0.1, [0-9]*.*",
        ] {
            assert!(Whitelist::parse(wide).has_wildcard(), "{wide}");
        }
        for narrow in [
            "",
            "127.0.0.1",
            "192.168.*.*",
            "10.*",
            "::1",
            "fe80::*",
            "203.0.113.2",
            "2001:DB8::*",
            "10.0.0.0/8",
        ] {
            assert!(!Whitelist::parse(narrow).has_wildcard(), "{narrow}");
        }
    }

    #[test]
    fn ip_and_host_matching_are_case_insensitive() -> Result<(), std::net::AddrParseError> {
        let v6_wl = Whitelist::parse("2001:DB8::*, ::FFFF:127.0.0.1");
        assert!(v6_wl.allows_ip("2001:db8::42".parse()?));
        assert!(v6_wl.allows_ip("127.0.0.1".parse()?));
        assert!(!v6_wl.allows_ip("192.0.2.9".parse()?));

        let host_wl = Whitelist::parse("Known.Example; *.Inside.Example");
        let mut headers = HeaderMap::new();
        headers.insert(HOST, HeaderValue::from_static("KNOWN.EXAMPLE:9091"));
        assert!(host_wl.allows_host(&headers));
        headers.insert(HOST, HeaderValue::from_static("Sub.INSIDE.Example"));
        assert!(host_wl.allows_host(&headers));
        Ok(())
    }

    #[test]
    fn loopback_peers_are_exempt_from_per_ip_tracking() -> Result<(), std::net::AddrParseError> {
        use crate::rpc::server::tracked_ip;
        for local in ["127.0.0.1", "::1", "::ffff:127.0.0.1"] {
            assert_eq!(tracked_ip(local.parse()?), None, "{local}");
        }
        assert_eq!(tracked_ip("192.0.2.5".parse()?), Some("192.0.2.5".parse()?));
        assert_eq!(
            tracked_ip("::ffff:192.0.2.5".parse()?),
            Some("192.0.2.5".parse()?)
        );
        assert_eq!(
            tracked_ip("2001:db8::1".parse()?),
            Some("2001:db8::1".parse()?)
        );
        Ok(())
    }
}
