use std::error::Error;
use std::io;
use std::time::Duration;

use http::HeaderMap;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

use super::HttpClient;
use crate::net::http_caps::ResponseKind;
use crate::net::http_pool::KeepAlive;
use crate::net::proxy::ProxyConfig;
use crate::net::ssrf::{AllowedUrl, SsrfPolicy};
use crate::net::telemetry::NetCounters;
use crate::seams::{EnvMode, PrivacyProfile};
use crate::spawner::DnsProcPool;

type TestResult = Result<(), Box<dyn Error>>;

async fn read_head(stream: &mut BufReader<TcpStream>) -> io::Result<()> {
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

/// Accepts one CONNECT, then answers `statuses` on the tunnel (keep-alive).
async fn serve_proxy(listener: TcpListener, statuses: Vec<u16>) -> io::Result<()> {
    let (stream, _) = listener.accept().await?;
    let mut stream = BufReader::new(stream);
    read_head(&mut stream).await?;
    stream
        .get_mut()
        .write_all(b"HTTP/1.1 200 OK\r\n\r\n")
        .await?;
    for status in &statuses {
        read_head(&mut stream).await?;
        let head = format!("HTTP/1.1 {status} X\r\nContent-Length: 0\r\n\r\n");
        stream.get_mut().write_all(head.as_bytes()).await?;
    }
    tokio::time::sleep(Duration::from_millis(200)).await;
    Ok(())
}

fn policy() -> Result<SsrfPolicy, Box<dyn Error>> {
    let env = EnvMode::Fixed(Default::default());
    Ok(SsrfPolicy::new(
        PrivacyProfile::UpstreamCompat,
        None,
        false,
        9091,
        &env,
    )?)
}

fn client<'a>(policy: &'a SsrfPolicy, proxy: Option<&'a ProxyConfig>) -> HttpClient<'a> {
    HttpClient {
        tls: None,
        proxy,
        policy,
        bind: None,
        ipv6_enabled: false,
        timeout: Duration::from_secs(3),
    }
}

async fn proxy_config(listener: &TcpListener) -> Result<ProxyConfig, Box<dyn Error>> {
    let raw = format!("http://{}", listener.local_addr()?);
    let env = EnvMode::Fixed(Default::default());
    ProxyConfig::from_settings(Some(&raw), &env)?.ok_or_else(|| "proxy configured".into())
}

#[tokio::test(flavor = "current_thread")]
async fn proxy_tunnel_counts_once_even_when_the_http_status_is_an_error() -> TestResult {
    for status in [404u16, 500] {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let proxy = proxy_config(&listener).await?;
        let policy = policy()?;
        let url = AllowedUrl::parse("http://127.0.0.1:9/x")?;
        let (mut dns, mut net) = (DnsProcPool::new(2), NetCounters::default());
        let http = client(&policy, Some(&proxy));
        let (served, got) = tokio::join!(
            serve_proxy(listener, vec![status]),
            http.get_kind_counted(
                &mut dns,
                &url,
                HeaderMap::new(),
                (false, ResponseKind::General),
                &mut net
            )
        );
        served?;
        assert_eq!(got?.status().as_u16(), status);
        assert_eq!((net.proxy_connect_ok, net.proxy_connect_err), (1, 0));
        assert_eq!(net.dns_misses, 1);
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn pooled_reuse_does_not_recount_the_proxy_connect() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let proxy = proxy_config(&listener).await?;
    let policy = policy()?;
    let url = AllowedUrl::parse("http://127.0.0.1:9/x")?;
    let (mut dns, mut idle) = (DnsProcPool::new(2), KeepAlive::default());
    let http = client(&policy, Some(&proxy));
    let fetch = async {
        for _ in 0..2 {
            http.get_keepalive(
                &mut crate::net::dns::DnsSource::Pool(&mut dns),
                &mut idle,
                &url,
                HeaderMap::new(),
                false,
                ResponseKind::General,
            )
            .await?;
        }
        Ok::<_, crate::error::EngineError>(())
    };
    let (served, fetched) = tokio::join!(serve_proxy(listener, vec![200, 200]), fetch);
    served?;
    fetched?;
    let counts = idle.take_telemetry();
    assert_eq!((counts.http_pool_hits, counts.http_pool_misses), (1, 1));
    assert_eq!((counts.proxy_connect_ok, counts.proxy_connect_err), (1, 0));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn failed_proxy_handshake_counts_an_error() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let proxy = proxy_config(&listener).await?;
    let policy = policy()?;
    let url = AllowedUrl::parse("http://127.0.0.1:9/x")?;
    let (mut dns, mut net) = (DnsProcPool::new(2), NetCounters::default());
    let http = client(&policy, Some(&proxy));
    let drop_it = async {
        let (stream, _) = listener.accept().await?;
        drop(stream);
        Ok::<_, io::Error>(())
    };
    let (dropped, got) = tokio::join!(
        drop_it,
        http.get_kind_counted(
            &mut dns,
            &url,
            HeaderMap::new(),
            (false, ResponseKind::General),
            &mut net
        )
    );
    dropped?;
    assert!(got.is_err());
    assert_eq!((net.proxy_connect_ok, net.proxy_connect_err), (0, 1));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn http_target_dns_counts_misses_and_errors() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let port = listener.local_addr()?.port();
    let policy = policy()?;
    let (mut dns, mut net) = (DnsProcPool::new(2), NetCounters::default());
    let http = client(&policy, None);
    let url = AllowedUrl::parse(&format!("http://localhost:{port}/x"))?;
    let serve = async {
        let (stream, _) = listener.accept().await?;
        let mut stream = BufReader::new(stream);
        read_head(&mut stream).await?;
        stream
            .get_mut()
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n")
            .await
    };
    let fetch = http.get_kind_counted(
        &mut dns,
        &url,
        HeaderMap::new(),
        (false, ResponseKind::General),
        &mut net,
    );
    let (served, got) = tokio::join!(serve, fetch);
    served?;
    got?;
    assert_eq!((net.dns_hits, net.dns_misses, net.dns_err), (0, 1, 0));
    let bad = AllowedUrl::parse("http://nonexistent.invalid:1/x")?;
    let failed = http
        .get_kind_counted(
            &mut dns,
            &bad,
            HeaderMap::new(),
            (false, ResponseKind::General),
            &mut net,
        )
        .await;
    assert!(failed.is_err());
    assert_eq!((net.dns_misses, net.dns_err), (1, 1));
    Ok(())
}
