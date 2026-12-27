//! Reuse and retry over in-memory streams, without sockets.

use std::io;
use std::time::Duration;

use http::HeaderMap;

use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream};

use super::*;
use crate::net::bind::BindAddresses;
use crate::net::dns::DnsSource;
use crate::net::http_caps::ResponseKind;
use crate::net::http_client::HttpClient;
use crate::net::ssrf::SsrfPolicy;
use crate::seams::{DnsHandle, EnvMode, PrivacyProfile};

type R<T = ()> = Result<T, Box<dyn std::error::Error>>;

/// Sends one request over a pooled in-memory connection that `serve` answers. It stays open if
/// `serve` returns its end.
async fn reuse<F: Future<Output = io::Result<Option<DuplexStream>>>>(
    serve: impl FnOnce(DuplexStream) -> F,
) -> R<(Result<Vec<u8>, EngineError>, [u64; 3], usize)> {
    let profile = PrivacyProfile::UpstreamCompat;
    let env = EnvMode::Fixed(Default::default());
    let policy = SsrfPolicy::new(profile, Some(true), true, 0, &env)?;
    // With both families off, a new connection fails before any socket is opened.
    let mut bind = BindAddresses::parse("127.0.0.1", "", profile)?;
    bind.ipv4_enabled = false;
    let client = HttpClient {
        tls: None,
        proxy: None,
        policy: &policy,
        bind: Some(bind),
        ipv6_enabled: false,
        timeout: Duration::from_secs(5),
    };
    let url = AllowedUrl::parse("http://192.0.2.1/announce")?;
    let (ours, theirs) = tokio::io::duplex(4096);
    let mut idle = KeepAlive::default();
    idle.store(PoolKey::of(&url, false), Live::open(Box::new(ours)).await?);
    let handle = DnsHandle::new(1, 1);
    let mut dns = DnsSource::Handle(&handle);
    let kind = ResponseKind::Announce;
    let fetch = client.get_keepalive(&mut dns, &mut idle, &url, HeaderMap::new(), false, kind);
    let (served, response) = tokio::join!(serve(theirs), fetch);
    let _still_open = served?;
    let net = idle.take_telemetry();
    let counts = [
        net.http_pool_hits,
        net.http_pool_misses,
        net.http_pool_stale,
    ];
    let body = response.map(|r| r.into_body().into_vec());
    Ok((body, counts, idle.idle_len()))
}

#[tokio::test(flavor = "current_thread")]
async fn stale_retry_win_increments_retry_ok_and_buckets_idle_age() -> R {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let url = AllowedUrl::parse(&format!("http://{addr}/announce"))?;
    let profile = PrivacyProfile::UpstreamCompat;
    let env = EnvMode::Fixed(Default::default());
    let policy = SsrfPolicy::new(profile, Some(true), true, 0, &env)?;
    let client = HttpClient {
        tls: None,
        proxy: None,
        policy: &policy,
        bind: None,
        ipv6_enabled: false,
        timeout: Duration::from_secs(5),
    };
    let (ours, mut theirs) = tokio::io::duplex(4096);
    let mut idle = KeepAlive::default();
    let old = tokio::time::Instant::now()
        .checked_sub(Duration::from_secs(10))
        .ok_or("instant underflow")?;
    idle.store_at(
        PoolKey::of(&url, false),
        Live::open(Box::new(ours)).await?,
        old,
    );

    let drop_stale = async move {
        let mut buf = [0u8; 1024];
        let _ = theirs.read(&mut buf).await?;
        drop(theirs);
        Ok::<(), io::Error>(())
    };
    let serve_fresh = async {
        let (mut stream, _) = listener.accept().await?;
        let mut buf = [0u8; 1024];
        let _ = stream.read(&mut buf).await?;
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok")
            .await
    };
    let handle = DnsHandle::new(1, 1);
    let mut dns = DnsSource::Handle(&handle);
    let fetch = client.get_keepalive(
        &mut dns,
        &mut idle,
        &url,
        HeaderMap::new(),
        false,
        ResponseKind::Announce,
    );
    let (r1, r2, resp) = tokio::time::timeout(Duration::from_secs(5), async {
        tokio::join!(drop_stale, serve_fresh, fetch)
    })
    .await?;
    r1?;
    r2?;
    assert_eq!(resp?.body().as_slice(), b"ok");
    let net = idle.take_telemetry();
    assert_eq!(
        (
            net.http_pool_hits,
            net.http_pool_misses,
            net.http_pool_stale,
            net.http_pool_retry_ok
        ),
        (1, 1, 1, 1)
    );
    assert_eq!(net.http_pool_idle_age_ms_buckets, [0, 0, 1, 0, 0, 0]);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn a_pooled_connection_is_reused_and_kept() -> R {
    let (body, counts, idle) = reuse(|mut server| async move {
        assert!(server.read(&mut [0; 1024]).await? > 0);
        let reply = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nde";
        server.write_all(reply).await?;
        Ok(Some(server))
    })
    .await?;
    assert_eq!((body?, counts, idle), (b"de".to_vec(), [1, 0, 0], 1));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn only_an_unanswered_reused_connection_is_retried_on_a_new_one() -> R {
    let (body, counts, idle) = reuse(|mut server| async move {
        assert!(server.read(&mut [0; 1024]).await? > 0);
        Ok(None)
    })
    .await?;
    // The retry reached the dial step: that is the second, missed, pool lookup.
    assert!(matches!(body, Err(EngineError::PrivacyBlocked(_))));
    assert_eq!((counts, idle), ([1, 1, 1], 0));

    let (body, counts, idle) = reuse(|mut server| async move {
        assert!(server.read(&mut [0; 1024]).await? > 0);
        let cut = b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nde";
        server.write_all(cut).await?;
        Ok(None)
    })
    .await?;
    assert!(body.is_err());
    assert_eq!((counts, idle), ([1, 0, 0], 0));
    Ok(())
}
