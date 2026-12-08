pub mod bind;
pub mod dns;
mod http_body;
pub mod http_caps;
pub mod http_client;
mod http_cookies;
pub mod http_fetch;
pub mod http_pool;
pub mod ip_cache;
pub mod proxy;
mod proxy_socks;
pub mod ssrf;
pub mod telemetry;
pub mod tls;
mod udp_errors;
pub mod udp_mux;

#[cfg(test)]
mod bind_ip_tests;
#[cfg(test)]
mod hardening_tests;
#[cfg(test)]
mod http_pool_tests;
#[cfg(test)]
mod http_tls_tests;
#[cfg(test)]
mod net_privacy_tests;
#[cfg(test)]
mod net_ssrf_tests;

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use crate::error::EngineError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpFamily {
    V4,
    V6,
}

impl IpFamily {
    pub const fn of(addr: IpAddr) -> Self {
        match addr {
            IpAddr::V4(_) => Self::V4,
            IpAddr::V6(_) => Self::V6,
        }
    }

    pub const fn unspecified(self) -> IpAddr {
        match self {
            Self::V4 => IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            Self::V6 => IpAddr::V6(Ipv6Addr::UNSPECIFIED),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FamilyPolicy {
    V4Only,
    #[default]
    DualStack,
    V6Only,
}

impl FamilyPolicy {
    pub const fn allows(self, family: IpFamily) -> bool {
        match self {
            Self::DualStack => true,
            Self::V4Only => matches!(family, IpFamily::V4),
            Self::V6Only => matches!(family, IpFamily::V6),
        }
    }

    pub fn disabled(family: IpFamily) -> EngineError {
        let name = match family {
            IpFamily::V4 => "IPv4",
            IpFamily::V6 => "IPv6",
        };
        EngineError::PrivacyBlocked(format!("{name} is disabled"))
    }

    pub const fn allows_addr(self, addr: SocketAddr) -> bool {
        self.allows(IpFamily::of(addr.ip()))
    }

    pub fn require(self, family: IpFamily) -> Result<(), EngineError> {
        if self.allows(family) {
            Ok(())
        } else {
            Err(Self::disabled(family))
        }
    }
}
