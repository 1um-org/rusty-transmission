//! Per-connection resolution on the bounded DNS/process pool.

use std::io::{self, ErrorKind};
use std::net::{SocketAddr, ToSocketAddrs};

use tokio::sync::oneshot;

use super::{FamilyPolicy, IpFamily};
use crate::error::EngineError;
use crate::spawner::DnsProcPool;

pub type DnsReply = oneshot::Receiver<Result<Vec<SocketAddr>, EngineError>>;

pub fn check_socket_addr(addr: SocketAddr, ipv6_enabled: bool) -> Result<(), EngineError> {
    let family = IpFamily::of(addr.ip());
    let policy = if ipv6_enabled {
        FamilyPolicy::DualStack
    } else {
        FamilyPolicy::V4Only
    };
    policy.require(family)
}

/// Keeps resolver order and filters out unusable address families.
pub fn filter_addresses(
    addresses: impl IntoIterator<Item = SocketAddr>,
    ipv6_enabled: bool,
) -> Result<Vec<SocketAddr>, EngineError> {
    let mut permitted = Vec::new();
    let mut rejected = false;
    for address in addresses {
        if check_socket_addr(address, ipv6_enabled).is_ok() {
            permitted.push(address);
        } else {
            rejected = true;
        }
    }
    if permitted.is_empty() {
        return Err(if rejected {
            EngineError::PrivacyBlocked("DNS returned no addresses in an enabled family".into())
        } else {
            io::Error::new(ErrorKind::NotFound, "DNS returned no addresses").into()
        });
    }
    Ok(permitted)
}

/// Submits a fresh lookup. The reactor should continue pumping the pool while awaiting replies.
pub fn submit_lookup(
    pool: &mut DnsProcPool,
    host: &str,
    port: u16,
    ipv6_enabled: bool,
) -> Result<DnsReply, EngineError> {
    let host = host.to_owned();
    pool.try_submit(move || {
        filter_addresses((host.as_str(), port).to_socket_addrs()?, ipv6_enabled)
    })
    .map_err(|error| io::Error::new(ErrorKind::WouldBlock, error).into())
}

/// Resolves a direct dial target. Proxied targets resolve at the proxy.
pub async fn resolve(
    pool: &mut DnsProcPool,
    host: &str,
    port: u16,
    ipv6_enabled: bool,
) -> Result<Vec<SocketAddr>, EngineError> {
    let mut reply = submit_lookup(pool, host, port, ipv6_enabled)?;
    let receive = |result: Result<_, oneshot::error::RecvError>| {
        result.map_err(|error| EngineError::from(io::Error::new(ErrorKind::BrokenPipe, error)))?
    };
    loop {
        tokio::select! {
            biased;
            result = &mut reply => return receive(result),
            progressed = pool.wait_next() => {
                if !progressed {
                    return receive(reply.await);
                }
            }
        }
    }
}
