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
use crate::seams::DNS_NEG_CACHE_TTL;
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
