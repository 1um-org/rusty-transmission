//! Idle connection expiry.

use super::*;

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn idle_expiry_is_protocol_tuned_and_evicts_on_checkout_store_and_evict() -> TestResult {
    let env = EnvMode::Fixed(Default::default());
    let policy = SsrfPolicy::new(COMPAT, Some(true), true, 0, &env)?;
    let http_url = AllowedUrl::parse("http://192.0.2.1:80/a")?;
    let https_url = AllowedUrl::parse("https://192.0.2.1:443/a")?;
    let http_key = PoolKey::of(&http_url, false);
    let https_key = PoolKey::of(&https_url, false);
    assert_eq!(http_key.idle_ttl(), HTTP_IDLE_TTL);
    assert_eq!(https_key.idle_ttl(), HTTPS_IDLE_TTL);

    let mut idle = KeepAlive::default();
    let t0 = tokio::time::Instant::now();
    let (a, _a_peer) = tokio::io::duplex(64);
    let (b, _b_peer) = tokio::io::duplex(64);
    idle.store_at(http_key.clone(), Live::open(Box::new(a)).await?, t0);
    idle.store_at(https_key.clone(), Live::open(Box::new(b)).await?, t0);
    assert_eq!(idle.idle_len(), 2);

    // At 65s, HTTP (>=60s) is expired while HTTPS (<90s) remains warm.
    idle.evict(t0 + Duration::from_secs(65));
    assert!(!idle.holds(&http_key));
    assert!(idle.holds(&https_key));

    // At 90s, HTTPS is also evicted on store_at and checkout.
    tokio::time::advance(Duration::from_secs(90)).await;
    let (c, _c_peer) = tokio::io::duplex(64);
    idle.store_at(
        http_key.clone(),
        Live::open(Box::new(c)).await?,
        tokio::time::Instant::now(),
    );
    assert!(!idle.holds(&https_key));
    assert_eq!(idle.idle_len(), 1);

    // Advance past HTTP_IDLE_TTL so checkout evicts the expired HTTP socket instead of reusing it.
    tokio::time::advance(HTTP_IDLE_TTL).await;
    let handle = DnsHandle::new(1, 1);
    let mut dns = DnsSource::Handle(&handle);
    let client = HttpClient {
        tls: None,
        proxy: None,
        policy: &policy,
        bind: None,
        ipv6_enabled: false,
        timeout: Duration::from_millis(50),
    };
    let res = client
        .get_keepalive(
            &mut dns,
            &mut idle,
            &http_url,
            HeaderMap::new(),
            false,
            ResponseKind::General,
        )
        .await;
    assert!(res.is_err());
    assert_eq!(idle.idle_len(), 0);
    let counts = idle.take_telemetry();
    assert_eq!((counts.http_pool_hits, counts.http_pool_misses), (0, 1));
    assert_eq!(counts.http_pool_idle_age_ms_buckets, [0; 6]);
    Ok(())
}
