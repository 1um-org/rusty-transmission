//! Per-connection resolution on the bounded DNS/process pool.

use std::io::{self, ErrorKind};
use std::net::{SocketAddr, ToSocketAddrs};
use std::time::Duration;

use tokio::sync::oneshot;

use super::http_caps::ResponseKind;
use super::telemetry::NetCounters;
use super::{FamilyPolicy, IpFamily};
use crate::error::EngineError;
use crate::seams::{DNS_NEG_CACHE_TTL, DnsHandle};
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

async fn lookup_store(
    handle: &DnsHandle,
    host: &str,
    port: u16,
    ttl: Duration,
) -> Result<Vec<SocketAddr>, EngineError> {
    let name = host.to_owned();
    let reply = crate::spawner::submit_dns(handle, move || {
        (name.as_str(), port)
            .to_socket_addrs()
            .map(Iterator::collect::<Vec<_>>)
    })?;
    let found = match reply.await {
        Ok(Ok(addrs)) => addrs,
        Ok(Err(error)) => {
            handle.store_negative(
                host,
                port,
                error.kind(),
                error.to_string(),
                DNS_NEG_CACHE_TTL,
            );
            handle.note_lookup_outcome(false);
            return Err(tag_dns_error(error).into());
        }
        Err(error) => {
            return Err(io::Error::new(ErrorKind::BrokenPipe, error).into());
        }
    };
    if !found.is_empty() {
        handle.store(host, port, found.clone(), ttl);
        handle.note_lookup_outcome(true);
        Ok(found)
    } else {
        handle.store_negative(
            host,
            port,
            ErrorKind::NotFound,
            "DNS returned no addresses".to_owned(),
            DNS_NEG_CACHE_TTL,
        );
        handle.note_lookup_outcome(false);
        Err(io::Error::new(ErrorKind::NotFound, "DNS returned no addresses").into())
    }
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
mod tests {
    use std::error::Error;

    use http::HeaderMap;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::TcpListener;

    use super::*;
    use crate::net::{
        bind::BindAddresses,
        http_caps::ResponseKind,
        http_client::HttpClient,
        proxy::ProxyConfig,
        ssrf::{AllowedUrl, SsrfPolicy},
    };
    use crate::seams::{EnvMode, PrivacyProfile};

    type TestResult = Result<(), Box<dyn Error>>;

    async fn get_cached(
        policy: &SsrfPolicy,
        proxy: Option<&ProxyConfig>,
        bind: Option<BindAddresses>,
        ipv6_enabled: bool,
        handle: &DnsHandle,
        url: &AllowedUrl,
        net: &mut NetCounters,
    ) -> Result<http::Response<tr_codec::BoundedBody>, EngineError> {
        let http = HttpClient {
            tls: None,
            proxy,
            policy,
            bind,
            ipv6_enabled,
            timeout: Duration::from_secs(3),
        };
        let (mut src, mode) = (DnsSource::Handle(handle), (false, ResponseKind::Announce));
        http.get_kind_counted_dns(&mut src, url, HeaderMap::new(), mode, net)
            .await
    }

    #[tokio::test(flavor = "current_thread")]
    async fn cached_dns_reapplies_family_ssrf_proxy_bind_and_clear() -> TestResult {
        let env = EnvMode::Fixed(Default::default());
        let prof = PrivacyProfile::UpstreamCompat;
        let strict = SsrfPolicy::new(prof, Some(false), false, 9091, &env)?;
        let allow = SsrfPolicy::new(prof, Some(true), false, 9091, &env)?;
        let handle = DnsHandle::new(2, 8);
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        handle.store("cached.test", addr.port(), vec![addr], GENERAL_TTL);
        let url = AllowedUrl::parse(&format!("http://cached.test:{}/a", addr.port()))?;
        let mut net = NetCounters::default();

        // SSRF, family+bind, and proxy checks are all re-applied on every cached hit.
        let r = get_cached(&strict, None, None, false, &handle, &url, &mut net).await;
        assert!(matches!(r, Err(EngineError::PrivacyBlocked(_))));
        assert_eq!((net.dns_hits, net.dns_misses), (1, 0));
        let v6 = BindAddresses::parse("", "::1", PrivacyProfile::VpnStrict)?;
        let r = get_cached(&allow, None, Some(v6), true, &handle, &url, &mut net).await;
        assert!(matches!(r, Err(EngineError::PrivacyBlocked(_))));
        let proxy =
            ProxyConfig::from_settings(Some("http://cached.test:8080"), &env)?.ok_or("proxy")?;
        let loc = AllowedUrl::parse("http://localhost:80/a")?;
        let r = get_cached(&strict, Some(&proxy), None, false, &handle, &loc, &mut net).await;
        assert!(matches!(r, Err(EngineError::PrivacyBlocked(_))));

        // Permitted cached hit dials with explicit bind without re-resolving; clear drops cache.
        let v4 = BindAddresses::parse("127.0.0.1", "", prof)?;
        let serve = async {
            let mut r = BufReader::new(listener.accept().await?.0);
            let mut line = String::new();
            while r.read_line(&mut line).await? != 0 && line != "\r\n" {
                line.clear();
            }
            let body = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok";
            r.get_mut().write_all(body).await
        };
        let fetch = get_cached(&allow, None, Some(v4), false, &handle, &url, &mut net);
        let (srv, got) = tokio::join!(serve, fetch);
        srv?;
        assert_eq!(got?.body().as_slice(), b"ok");
        assert_eq!((net.dns_hits, net.dns_misses), (3, 0));
        handle.clear();
        assert_eq!(handle.cache_len(), 0);
        assert!(handle.cached("cached.test", addr.port()).is_none());
        Ok(())
    }

    #[tokio::test(flavor = "current_thread")]
    async fn negative_dns_cache_bounds_ttl_evicts_clears_and_tags_degraded() -> TestResult {
        use std::time::Instant;

        assert_eq!(DnsLookupKind::HttpTracker.ttl(), Duration::from_secs(180));
        assert_eq!(DnsLookupKind::UdpTracker.ttl(), Duration::from_secs(180));
        assert_eq!(DnsLookupKind::Webseed.ttl(), Duration::from_secs(180));
        assert_eq!(DnsLookupKind::General.ttl(), Duration::from_secs(60));
        assert_eq!(
            DnsLookupKind::from(ResponseKind::Announce),
            DnsLookupKind::HttpTracker
        );
        assert_eq!(
            DnsLookupKind::from(ResponseKind::Webseed),
            DnsLookupKind::Webseed
        );
        assert_eq!(
            DnsLookupKind::from(ResponseKind::General),
            DnsLookupKind::General
        );

        let handle = DnsHandle::new(2, 8);
        let addr: SocketAddr = "192.0.2.5:80".parse()?;
        handle.store("clamp-low.test", 80, vec![addr], Duration::from_secs(5));
        assert!(handle.cached_ttl("clamp-low.test", 80).ok_or("ttl")? >= Duration::from_secs(59));
        handle.store("clamp-high.test", 80, vec![addr], Duration::from_secs(999));
        assert!(handle.cached_ttl("clamp-high.test", 80).ok_or("ttl")? <= Duration::from_secs(300));

        let mut net = NetCounters::default();
        let first = resolve_counted_kind(
            &handle,
            "broken.invalid",
            80,
            false,
            DnsLookupKind::HttpTracker,
            &mut net,
        )
        .await;
        assert!(first.is_err());
        assert_eq!(
            (net.dns_err, net.dns_neg_hits, net.dns_err_degraded),
            (1, 0, 0)
        );
        assert_eq!(handle.neg_cache_len(), 1);

        // Repeat lookup hits negative cache without invoking resolver or bumping dns_err.
        let second = resolve_counted_kind(
            &handle,
            "broken.invalid",
            80,
            false,
            DnsLookupKind::HttpTracker,
            &mut net,
        )
        .await;
        assert!(second.is_err());
        assert_eq!((net.dns_err, net.dns_neg_hits), (1, 1));

        // Clear drops both positive and negative caches and enters a degraded window.
        handle.clear();
        assert_eq!((handle.cache_len(), handle.neg_cache_len()), (0, 0));
        assert!(handle.is_degraded());

        let during_rebind = resolve_counted_kind(
            &handle,
            "broken2.invalid",
            80,
            false,
            DnsLookupKind::Webseed,
            &mut net,
        )
        .await;
        assert!(during_rebind.is_err());
        assert_eq!((net.dns_err, net.dns_err_degraded), (2, 1));

        // Negative cache expiry and bounded capacity eviction.
        handle.clear();
        handle.set_degraded(false);
        let now = Instant::now();
        for i in 0..=crate::seams::DNS_NEG_CACHE_ENTRIES {
            handle.store_negative_at(
                &format!("neg-{i}.invalid"),
                80,
                ErrorKind::NotFound,
                "nxdomain".to_owned(),
                DNS_NEG_CACHE_TTL,
                now,
            );
        }
        assert_eq!(handle.neg_cache_len(), crate::seams::DNS_NEG_CACHE_ENTRIES);
        assert!(
            handle
                .cached_negative_at("neg-1.invalid", 80, now + DNS_NEG_CACHE_TTL)
                .is_none()
        );
        Ok(())
    }
}
