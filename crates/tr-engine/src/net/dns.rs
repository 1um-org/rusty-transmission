//! Per-connection resolution on the bounded DNS/process pool.

use std::io::{self, ErrorKind};
use std::net::{SocketAddr, ToSocketAddrs};
use std::time::Duration;

use tokio::sync::oneshot;

use super::telemetry::NetCounters;
use super::{FamilyPolicy, IpFamily};
use crate::error::EngineError;
use crate::seams::DnsHandle;
use crate::spawner::DnsProcPool;

pub type DnsReply = oneshot::Receiver<Result<Vec<SocketAddr>, EngineError>>;

const DEFAULT_TTL: Duration = Duration::from_secs(60);

/// Maps `::ffff:a.b.c.d` to IPv4 so family and SSRF checks see the real target.
pub fn canonical(addr: SocketAddr) -> SocketAddr {
    SocketAddr::new(addr.ip().to_canonical(), addr.port())
}

pub fn check_socket_addr(addr: SocketAddr, ipv6_enabled: bool) -> Result<(), EngineError> {
    let family = IpFamily::of(addr.ip().to_canonical());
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
    for address in addresses.into_iter().map(canonical) {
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
    pool.try_submit_cancellable(move || {
        filter_addresses((host.as_str(), port).to_socket_addrs()?, ipv6_enabled)
    })
    .map_err(|error| io::Error::new(ErrorKind::WouldBlock, error).into())
}

/// Resolves through the clonable handle, serving repeat lookups from the TTL cache.
pub async fn resolve_cached(
    handle: &DnsHandle,
    host: &str,
    port: u16,
    ipv6_enabled: bool,
) -> Result<Vec<SocketAddr>, EngineError> {
    resolve_counted(
        handle,
        host,
        port,
        ipv6_enabled,
        &mut NetCounters::default(),
    )
    .await
}

/// Like `resolve_cached`, counting cache hits, resolver lookups, and failures.
pub async fn resolve_counted(
    handle: &DnsHandle,
    host: &str,
    port: u16,
    ipv6_enabled: bool,
    counters: &mut NetCounters,
) -> Result<Vec<SocketAddr>, EngineError> {
    let cached = handle.cached(host, port);
    let hit = cached.is_some();
    let result = match cached {
        Some(found) => filter_addresses(found, ipv6_enabled),
        None => lookup_store(handle, host, port, ipv6_enabled).await,
    };
    counters.dns(hit, result.is_ok());
    result
}

async fn lookup_store(
    handle: &DnsHandle,
    host: &str,
    port: u16,
    ipv6_enabled: bool,
) -> Result<Vec<SocketAddr>, EngineError> {
    let name = host.to_owned();
    let reply = crate::spawner::submit_dns(handle, move || {
        (name.as_str(), port)
            .to_socket_addrs()
            .map(Iterator::collect::<Vec<_>>)
    })?;
    let found = reply
        .await
        .map_err(|error| io::Error::new(ErrorKind::BrokenPipe, error))??;
    let addresses = filter_addresses(found, ipv6_enabled)?;
    handle.store(host, port, addresses.clone(), DEFAULT_TTL);
    Ok(addresses)
}

/// Pool lookup that counts one resolver miss or error (the pool has no TTL cache).
pub async fn resolve_counting(
    pool: &mut DnsProcPool,
    host: &str,
    port: u16,
    ipv6_enabled: bool,
    counters: &mut NetCounters,
) -> Result<Vec<SocketAddr>, EngineError> {
    let result = resolve(pool, host, port, ipv6_enabled).await;
    counters.dns(false, result.is_ok());
    result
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
