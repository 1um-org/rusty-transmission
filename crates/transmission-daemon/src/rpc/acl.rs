//! Independent TCP address and HTTP Host allowlists.

use std::net::IpAddr;

use http::HeaderMap;
use http::header::HOST;
use http::uri::Authority;
use tr_codec::wildmat;

pub(super) struct Whitelist(Vec<String>);

impl Whitelist {
    pub(super) fn parse(text: &str) -> Self {
        Self(
            text.split([',', ';'])
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(str::to_owned)
                .collect(),
        )
    }

    pub(super) fn allows_ip(&self, address: IpAddr) -> bool {
        match address.to_canonical() {
            IpAddr::V4(v4) => self.matches(&v4.to_string()),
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
            return ipv6.parse::<std::net::Ipv6Addr>().is_ok();
        }
        hostname.parse::<IpAddr>().is_ok()
            || hostname.eq_ignore_ascii_case("localhost")
            || hostname.eq_ignore_ascii_case("localhost.")
            || self.matches(hostname)
    }

    fn matches(&self, name: &str) -> bool {
        self.0.iter().any(|pattern| wildmat::matches(name, pattern))
    }
}
