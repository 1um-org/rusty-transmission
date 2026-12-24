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
        match self {
            Self::Handle(handle) => {
                resolve_counted(handle, host, port, ipv6_enabled, counters).await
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
    let found = match cached {
        Some(found) => Ok(found),
        None => lookup_store(handle, host, port).await,
    };
    counters.dns(hit, found.is_ok());
    filter_addresses(found?, ipv6_enabled)
}

async fn lookup_store(
    handle: &DnsHandle,
    host: &str,
    port: u16,
) -> Result<Vec<SocketAddr>, EngineError> {
    let name = host.to_owned();
    let reply = crate::spawner::submit_dns(handle, move || {
        (name.as_str(), port)
            .to_socket_addrs()
            .map(Iterator::collect::<Vec<_>>)
    })?;
    let found = reply
        .await
        .map_err(|error| io::Error::new(ErrorKind::BrokenPipe, error))?
        .map_err(tag_dns_error)?;
    if !found.is_empty() {
        handle.store(host, port, found.clone(), DEFAULT_TTL);
    }
    Ok(found)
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
        handle.store("cached.test", addr.port(), vec![addr], DEFAULT_TTL);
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
}
