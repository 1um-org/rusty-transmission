use std::error::Error;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use bytes::Bytes;
use http::HeaderMap;
use http_body_util::Full;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

use super::dns::resolve_cached;
use super::http_body::stream_to_file;
use super::http_caps::ResponseKind;
use super::http_client::HttpClient;
use super::http_pool::{KeepAlive, MAX_IDLE};
use super::ssrf::{AllowedUrl, SsrfPolicy};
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
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let path = std::env::temp_dir().join(format!("tr-h13-{}-{stamp}", std::process::id()));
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
        let hit = resolve_cached(&handle, "cached.invalid", 6969, false).await?;
        assert_eq!(hit, [stored]);
        assert_eq!(handle.pending(), 0);
        assert!(handle.cached("cached.invalid", 1).is_none());
        let v6: SocketAddr = "[2001:db8::1]:6969".parse()?;
        handle.store("v6.invalid", 6969, vec![v6], Duration::from_secs(600));
        assert!(matches!(
            resolve_cached(&handle, "v6.invalid", 6969, false).await,
            Err(EngineError::PrivacyBlocked(_))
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
                        &mut dns,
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
        Ok(())
    })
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
            let head = "HTTP/1.1 200 OK\r\nContent-Length: 300000\r\n\r\n";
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
        assert!(result.is_err());
        assert_eq!(idle.idle_len(), 0);
        Ok(())
    })
}

#[test]
fn streaming_download_writes_to_disk_within_the_cap_only() -> TestResult {
    runtime()?.block_on(async {
        let dir = TempDir::new()?;
        let body = || Full::new(Bytes::from(vec![7u8; 200_000]));
        let ok = dir.0.join("ok.bin");
        assert_eq!(stream_to_file(body(), &ok, 200_000).await?, 200_000);
        assert_eq!(fs::metadata(&ok)?.len(), 200_000);
        let over = dir.0.join("over.bin");
        assert!(stream_to_file(body(), &over, 199_999).await.is_err());
        assert!(!over.exists());
        assert_eq!(ResponseKind::Blocklist.cap(), 256 << 20);
        Ok(())
    })
}

#[test]
fn http_streaming_request_saves_the_body_without_buffering() -> TestResult {
    runtime()?.block_on(async {
        let dir = TempDir::new()?;
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let url = AllowedUrl::parse(&format!("http://{}/list", listener.local_addr()?))?;
        let serve = async {
            let (stream, _) = listener.accept().await?;
            let mut stream = BufReader::new(stream);
            read_request(&mut stream).await?;
            reply(&mut stream, &[9u8; 5000]).await
        };
        let policy = SsrfPolicy::new(
            COMPAT,
            None,
            false,
            9091,
            &EnvMode::Fixed(Default::default()),
        )?;
        let target = dir.0.join("list.bin");
        let (mut dns, mut idle) = (DnsProcPool::new(2), KeepAlive::default());
        let http = client(&policy);
        let (served, response) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(
                serve,
                http.get_to_file(
                    &mut dns,
                    &mut idle,
                    &url,
                    HeaderMap::new(),
                    false,
                    (&target, 5000)
                )
            )
        })
        .await?;
        served?;
        assert_eq!(*response?.body(), 5000);
        assert_eq!(fs::read(&target)?, vec![9u8; 5000]);
        Ok(())
    })
}
