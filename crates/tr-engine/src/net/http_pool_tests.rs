use std::error::Error;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use http::HeaderMap;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tr_codec::CodecError;

use super::dns::{DnsSource, resolve_cached, resolve_counted};
use super::http_caps::ResponseKind;
use super::http_client::HttpClient;
use super::http_fetch::{FetchOptions, fetch_inner};
use super::http_pool::{HTTP_IDLE_TTL, HTTPS_IDLE_TTL, KeepAlive, Live, MAX_IDLE, PoolKey};
use super::ssrf::{AllowedUrl, SsrfPolicy};
use super::telemetry::NetCounters;
use super::tls::SharedTlsConfig;
use crate::error::EngineError;
use crate::seams::{DnsHandle, EnvMode, PrivacyProfile};
use crate::spawner::DnsProcPool;

type TestResult = Result<(), Box<dyn Error>>;
const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;
const TEST_CA: &str = r#"
-----BEGIN CERTIFICATE-----
MIIBnjCCAUOgAwIBAgIUAq7Y4iCY7oGckHAMzeQKmUMnmz0wCgYIKoZIzj0EAwIw
JDEiMCAGA1UEAwwZdHItZW5naW5lIG9mZmxpbmUgdGVzdCBDQTAeFw0yNjEyMDEw
MTE1MjBaFw0zNjExMjgwMTE1MjBaMCQxIjAgBgNVBAMMGXRyLWVuZ2luZSBvZmZs
aW5lIHRlc3QgQ0EwWTATBgcqhkjOPQIBBggqhkjOPQMBBwNCAARyaL10L5Ou3MvA
2fOLb6LSihrHBEEXq5xy5bzyeY2MP+Kp4qxk9Jm2ogPek7tbWxpFKTv2DPw43ItC
4e4rnE8xo1MwUTAdBgNVHQ4EFgQUuz///eBQIYYWPrzta8DghVfDJ+swHwYDVR0j
BBgwFoAUuz///eBQIYYWPrzta8DghVfDJ+swDwYDVR0TAQH/BAUwAwEB/zAKBggq
hkjOPQQDAgNJADBGAiEA7BdnuOef6q8LfjQ+3gw8CMi6IU9WDm9qqLZ1q35XJSEC
IQCSvS5LDsF1Jt2E9hbUojY0VaKmcE0VmLsH4VixmNtbEQ==
-----END CERTIFICATE-----
"#;

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> io::Result<Self> {
        let path = crate::seams::temp_root::unique_temp_root("tr-h13");
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn runtime() -> io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(4)
        .build()
}

fn client(policy: &SsrfPolicy) -> HttpClient<'_> {
    HttpClient {
        tls: None,
        proxy: None,
        policy,
        bind: None,
        ipv6_enabled: false,
        timeout: Duration::from_secs(3),
    }
}

async fn read_request(stream: &mut BufReader<TcpStream>) -> io::Result<()> {
    loop {
        let mut line = String::new();
        if stream.read_line(&mut line).await? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if line == "\r\n" {
            return Ok(());
        }
    }
}

async fn reply(stream: &mut BufReader<TcpStream>, body: &[u8]) -> io::Result<()> {
    let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len());
    stream.get_mut().write_all(head.as_bytes()).await?;
    stream.get_mut().write_all(body).await
}

#[test]
fn tls_config_is_parsed_once_and_shared() -> TestResult {
    let dir = TempDir::new()?;
    let ca = dir.0.join("ca.pem");
    fs::write(&ca, TEST_CA)?;
    let env = EnvMode::Fixed([(OsString::from("CURL_CA_BUNDLE"), ca.clone().into())].into());
    let shared = SharedTlsConfig::from_env(&env)?;
    let copy = shared.clone();
    fs::remove_file(&ca)?;
    // Reuse needs no file access; building a fresh config would now fail.
    assert!(shared.shares_config_with(&copy));
    assert!(SharedTlsConfig::from_env(&env).is_err());
    Ok(())
}

#[test]
fn dns_ttl_cache_serves_repeat_lookups_without_resolving() -> TestResult {
    runtime()?.block_on(async {
        let handle = DnsHandle::new(2, 8);
        let stored: SocketAddr = "192.0.2.9:6969".parse()?;
        handle.store("Cached.invalid", 6969, vec![stored], Duration::from_secs(1));
        assert_eq!(handle.cached("cached.invalid", 6969), Some(vec![stored]));
        // The name cannot resolve, so only the cache can answer.
        let mut counts = NetCounters::default();
        let hit = resolve_counted(&handle, "cached.invalid", 6969, false, &mut counts).await?;
        assert_eq!(hit, [stored]);
        assert_eq!(
            (counts.dns_hits, counts.dns_misses, counts.dns_err),
            (1, 0, 0)
        );
        let v6_miss = resolve_counted(&handle, "x.invalid", 1, false, &mut counts).await;
        assert!(v6_miss.is_err() || counts.dns_misses == 1);
        assert_eq!(counts.dns_hits + counts.dns_misses + counts.dns_err, 2);
        assert_eq!(handle.pending(), 0);
        assert!(handle.cached("cached.invalid", 1).is_none());
        let v6: SocketAddr = "[2001:db8::1]:6969".parse()?;
        handle.store("v6.invalid", 6969, vec![v6], Duration::from_secs(600));
        assert!(matches!(
            resolve_cached(&handle, "v6.invalid", 6969, false).await,
            Err(EngineError::Io(e)) if e.kind() == std::io::ErrorKind::AddrNotAvailable
        ));
        Ok(())
    })
}

#[test]
fn keepalive_reuses_one_socket_for_sequential_requests() -> TestResult {
    runtime()?.block_on(async {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let url = AllowedUrl::parse(&format!("http://{}/a", listener.local_addr()?))?;
        let (done_tx, done_rx) = tokio::sync::oneshot::channel::<()>();
        let serve = async {
            let (stream, _) = listener.accept().await?;
            let mut stream = BufReader::new(stream);
            for body in [b"one".as_slice(), b"two"] {
                read_request(&mut stream).await?;
                reply(&mut stream, body).await?;
            }
            // Keep the socket open until the client has checked reuse.
            let _ = done_rx.await;
            Ok::<(), io::Error>(())
        };
        let policy = SsrfPolicy::new(
            COMPAT,
            None,
            false,
            9091,
            &EnvMode::Fixed(Default::default()),
        )?;
        let client = client(&policy);
        let (mut dns, mut idle) = (DnsProcPool::new(2), KeepAlive::default());
        let fetch = async {
            let mut bodies = Vec::new();
            for _ in 0..2 {
                let response = client
                    .get_keepalive(
                        &mut DnsSource::Pool(&mut dns),
                        &mut idle,
                        &url,
                        HeaderMap::new(),
                        false,
                        ResponseKind::General,
                    )
                    .await?;
                bodies.push(response.body().as_slice().to_vec());
                assert_eq!(idle.idle_len(), 1);
            }
            let _ = done_tx.send(());
            Ok::<_, EngineError>(bodies)
        };
        let (served, bodies) =
            tokio::time::timeout(Duration::from_secs(5), async { tokio::join!(serve, fetch) })
                .await?;
        served?;
        assert_eq!(bodies?, [b"one".to_vec(), b"two".to_vec()]);
        assert!(idle.idle_len() <= MAX_IDLE);
        let counts = idle.take_telemetry();
        assert_eq!((counts.http_pool_hits, counts.http_pool_misses), (1, 1));
        assert_eq!(counts.http_pool_stale, 0);
        assert_eq!(counts.http_pool_idle_age_ms_buckets.iter().sum::<u64>(), 1);
        Ok(())
    })
}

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

#[test]
fn responses_over_the_kind_cap_are_rejected_and_close_the_connection() -> TestResult {
    runtime()?.block_on(async {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let url = AllowedUrl::parse(&format!("http://{}/big", listener.local_addr()?))?;
        let serve = async {
            let (stream, _) = listener.accept().await?;
            let mut stream = BufReader::new(stream);
            read_request(&mut stream).await?;
            let head = "HTTP/1.1 206 Partial Content\r\nContent-Length: 300000\r\n\r\n";
            stream.get_mut().write_all(head.as_bytes()).await
        };
        let policy = SsrfPolicy::new(
            COMPAT,
            None,
            false,
            9091,
            &EnvMode::Fixed(Default::default()),
        )?;
        let (mut dns, mut idle) = (DnsProcPool::new(2), KeepAlive::default());
        let mut dns = DnsSource::Pool(&mut dns);
        let http = client(&policy);
        let (served, result) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(
                serve,
                http.get_keepalive(
                    &mut dns,
                    &mut idle,
                    &url,
                    HeaderMap::new(),
                    false,
                    ResponseKind::Webseed
                )
            )
        })
        .await?;
        served?;
        assert!(matches!(
            result,
            Err(EngineError::Codec(CodecError::TooLarge { max }))
                if max == ResponseKind::Webseed.cap()
        ));
        assert_eq!(idle.idle_len(), 0);
        Ok(())
    })
}

#[test]
fn shared_handle_fetches_reuse_one_idle_connection() -> TestResult {
    runtime()?.block_on(async {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let handle = DnsHandle::new(1, 1);
        handle.store(
            "seed.test",
            addr.port(),
            vec![addr],
            Duration::from_secs(60),
        );
        let url = format!("http://seed.test:{}/a", addr.port());
        let serve = async {
            let mut stream = BufReader::new(listener.accept().await?.0);
            for body in [b"one", b"two"] {
                read_request(&mut stream).await?;
                reply(&mut stream, body).await?;
            }
            Ok::<(), io::Error>(())
        };
        let env = EnvMode::Fixed(Default::default());
        let policy = SsrfPolicy::new(COMPAT, Some(true), false, 9091, &env)?;
        let (http, mut idle) = (client(&policy), KeepAlive::default());
        let fetch = async {
            for _ in 0..2 {
                let options = FetchOptions {
                    url: &url,
                    headers: HeaderMap::new(),
                    range: None,
                    cookies: &[],
                    profile: COMPAT,
                    now_unix: 1,
                };
                let (mut dns, mut net) = (DnsSource::Handle(&handle), NetCounters::default());
                let (idle, kind) = (Some(&mut idle), ResponseKind::General);
                fetch_inner(&http, &mut dns, idle, options, kind, None, &mut net).await?;
            }
            Ok::<(), EngineError>(())
        };
        let both = async { tokio::join!(serve, fetch) };
        let (served, fetched) = tokio::time::timeout(Duration::from_secs(5), both).await?;
        served?;
        fetched?;
        let counts = idle.take_telemetry();
        assert_eq!((counts.http_pool_hits, counts.http_pool_misses), (1, 1));
        assert_eq!((counts.dns_hits, counts.dns_misses), (1, 0));
        Ok(())
    })
}
