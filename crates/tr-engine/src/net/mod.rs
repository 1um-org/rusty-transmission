pub mod bind;
pub mod dns;
pub mod http_client;
pub mod http_fetch;
pub mod ip_cache;
pub mod proxy;
pub mod ssrf;
pub mod tls;
pub mod udp_mux;

#[cfg(test)]
mod bind_ip_tests;
#[cfg(test)]
mod http_tls_tests;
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
}

impl FamilyPolicy {
    pub const fn allows(self, family: IpFamily) -> bool {
        matches!(self, Self::DualStack) || matches!(family, IpFamily::V4)
    }

    pub const fn allows_addr(self, addr: SocketAddr) -> bool {
        self.allows(IpFamily::of(addr.ip()))
    }

    pub fn require(self, family: IpFamily) -> Result<(), EngineError> {
        if self.allows(family) {
            Ok(())
        } else {
            Err(EngineError::PrivacyBlocked("IPv6 is disabled".into()))
        }
    }
}
