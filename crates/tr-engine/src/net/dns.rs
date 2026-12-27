//! Per-connection resolution on the bounded DNS/process pool.

use std::io::{self, ErrorKind};
use std::net::{SocketAddr, ToSocketAddrs};
use std::time::Duration;

use tokio::sync::oneshot;

mod store;

use self::store::lookup_store;
use super::http_caps::ResponseKind;
use super::telemetry::NetCounters;
use super::{FamilyPolicy, IpFamily};
use crate::error::EngineError;
use crate::seams::DnsHandle;
use crate::spawner::DnsProcPool;

pub type DnsReply = oneshot::Receiver<Result<Vec<SocketAddr>, EngineError>>;

const TRACKER_WEBSEED_TTL: Duration = Duration::from_secs(180);
const GENERAL_TTL: Duration = Duration::from_secs(60);

/// Purpose/protocol of a DNS lookup, selecting a bounded cache TTL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DnsLookupKind {
    HttpTracker,
    UdpTracker,
    Webseed,
    #[default]
    General,
}

impl DnsLookupKind {
    pub const fn ttl(self) -> Duration {
        match self {
            Self::HttpTracker | Self::UdpTracker | Self::Webseed => TRACKER_WEBSEED_TTL,
            Self::General => GENERAL_TTL,
        }
    }
}

impl From<ResponseKind> for DnsLookupKind {
    fn from(kind: ResponseKind) -> Self {
        match kind {
            ResponseKind::Announce => Self::HttpTracker,
            ResponseKind::Webseed => Self::Webseed,
            ResponseKind::Blocklist | ResponseKind::General => Self::General,
        }
    }
}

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
            let message = "DNS returned no addresses in an enabled family";
            io::Error::new(ErrorKind::AddrNotAvailable, message).into()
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
        let resolved = (host.as_str(), port)
            .to_socket_addrs()
            .map_err(tag_dns_error)?;
        filter_addresses(resolved, ipv6_enabled)
    })
    .map_err(|error| io::Error::new(ErrorKind::WouldBlock, error).into())
}

#[derive(Debug, thiserror::Error)]
#[error("DNS lookup failed: {0}")]
pub(crate) struct LookupError(#[source] io::Error);

pub(crate) fn tag_dns_error(error: io::Error) -> io::Error {
    io::Error::new(error.kind(), LookupError(error))
}

/// DNS resolver source: either the shared TTL-cached `DnsHandle` or a legacy `DnsProcPool`.
pub enum DnsSource<'a> {
    Handle(&'a DnsHandle),
    Pool(&'a mut DnsProcPool),
}

impl DnsSource<'_> {
    pub async fn resolve_counted(
        &mut self,
        host: &str,
        port: u16,
        ipv6_enabled: bool,
        counters: &mut NetCounters,
    ) -> Result<Vec<SocketAddr>, EngineError> {
        self.resolve_counted_kind(host, port, ipv6_enabled, DnsLookupKind::General, counters)
            .await
    }

    pub async fn resolve_counted_kind(
        &mut self,
        host: &str,
        port: u16,
        ipv6_enabled: bool,
        kind: DnsLookupKind,
        counters: &mut NetCounters,
    ) -> Result<Vec<SocketAddr>, EngineError> {
        match self {
            Self::Handle(handle) => {
                resolve_counted_kind(handle, host, port, ipv6_enabled, kind, counters).await
            }
            Self::Pool(pool) => resolve_counting(pool, host, port, ipv6_enabled, counters).await,
        }
    }
}

/// Resolves through the clonable handle, serving repeat lookups from the TTL cache.
pub async fn resolve_cached(
    handle: &DnsHandle,
    host: &str,
    port: u16,
    ipv6_enabled: bool,
) -> Result<Vec<SocketAddr>, EngineError> {
    resolve_cached_kind(handle, host, port, ipv6_enabled, DnsLookupKind::General).await
}

/// Like `resolve_cached`, using a protocol/purpose-specific bounded TTL.
pub async fn resolve_cached_kind(
    handle: &DnsHandle,
    host: &str,
    port: u16,
    ipv6_enabled: bool,
    kind: DnsLookupKind,
) -> Result<Vec<SocketAddr>, EngineError> {
    resolve_counted_kind(
        handle,
        host,
        port,
        ipv6_enabled,
        kind,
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
    resolve_counted_kind(
        handle,
        host,
        port,
        ipv6_enabled,
        DnsLookupKind::General,
        counters,
    )
    .await
}

/// Like `resolve_counted`, applying protocol-aware TTLs and checking the negative DNS cache.
pub async fn resolve_counted_kind(
    handle: &DnsHandle,
    host: &str,
    port: u16,
    ipv6_enabled: bool,
    kind: DnsLookupKind,
    counters: &mut NetCounters,
) -> Result<Vec<SocketAddr>, EngineError> {
    if handle.is_degraded() {
        counters.set_degraded_window(true);
    }
    if let Some(found) = handle.cached(host, port) {
        counters.dns(true, true);
        return filter_addresses(found, ipv6_enabled);
    }
    if let Some((err_kind, message)) = handle.cached_negative(host, port) {
        counters.dns_neg_hit();
        return Err(tag_dns_error(io::Error::new(err_kind, message)).into());
    }
    let found = lookup_store(handle, host, port, kind.ttl()).await;
    counters.dns(false, found.is_ok());
    filter_addresses(found?, ipv6_enabled)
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
    counters.dns(false, answered(&result));
    result
}

/// Whether the resolver answered: only the family filter's errors count as an answer.
pub(super) fn answered<T>(result: &Result<T, EngineError>) -> bool {
    result.as_ref().err().is_none_or(|error| {
        matches!(error, EngineError::Io(io)
            if matches!(io.kind(), ErrorKind::NotFound | ErrorKind::AddrNotAvailable)
                && !io.get_ref().is_some_and(|cause| cause.is::<LookupError>()))
    })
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

#[cfg(test)]
mod tests;
