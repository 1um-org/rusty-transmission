use std::error::Error;
use std::time::Duration;

use http::HeaderMap;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

use super::{FetchOptions, fetch_kind, fetch_to_file};
use crate::net::http_caps::ResponseKind;
use crate::net::http_client::HttpClient;
use crate::net::ssrf::SsrfPolicy;
use crate::seams::{EnvMode, PrivacyProfile};
use crate::spawner::DnsProcPool;

type TestResult = Result<(), Box<dyn Error>>;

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

fn options(url: &str) -> FetchOptions<'_> {
    FetchOptions {
        url,
        headers: HeaderMap::new(),
        range: None,
        cookies: &[],
        profile: PrivacyProfile::UpstreamCompat,
        now_unix: 0,
    }
}

async fn read_request(stream: &mut BufReader<TcpStream>) -> std::io::Result<()> {
    loop {
        let mut line = String::new();
        if stream.read_line(&mut line).await? == 0 || line == "\r\n" {
            return Ok(());
        }
    }
}

fn policy() -> Result<SsrfPolicy, Box<dyn Error>> {
    Ok(SsrfPolicy::new(
        PrivacyProfile::UpstreamCompat,
        None,
        false,
        9091,
        &EnvMode::Fixed(Default::default()),
    )?)
}

fn runtime() -> std::io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(4)
        .build()
}

#[test]
fn fetch_to_file_follows_redirects_and_streams_to_disk() -> TestResult {
    runtime()?.block_on(async {
        let dir = std::env::temp_dir().join(format!("tr-fetch-{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        let target = dir.join("list.bin");
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let url = format!("http://{}/start", listener.local_addr()?);
        let serve = async {
            let (stream, _) = listener.accept().await?;
            let mut stream = BufReader::new(stream);
            read_request(&mut stream).await?;
            let head = "HTTP/1.1 302 Found\r\nLocation: /list\r\nContent-Length: 0\r\n\r\n";
            stream.get_mut().write_all(head.as_bytes()).await?;
            let (stream, _) = listener.accept().await?;
            let mut stream = BufReader::new(stream);
            read_request(&mut stream).await?;
            let body = vec![5u8; 300_000];
            let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len());
            stream.get_mut().write_all(head.as_bytes()).await?;
            stream.get_mut().write_all(&body).await
        };
        let policy = policy()?;
        let mut pool = DnsProcPool::new(2);
        let http = client(&policy);
        let (served, len) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(
                serve,
                fetch_to_file(&http, &mut pool, options(&url), &target)
            )
        })
        .await?;
        served?;
        assert_eq!(len?, 300_000);
        assert_eq!(std::fs::read(&target)?, vec![5u8; 300_000]);
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    })
}

#[test]
fn fetch_kind_enforces_the_kind_cap() -> TestResult {
    runtime()?.block_on(async {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let url = format!("http://{}/big", listener.local_addr()?);
        let serve = async {
            let (stream, _) = listener.accept().await?;
            let mut stream = BufReader::new(stream);
            read_request(&mut stream).await?;
            let head = "HTTP/1.1 200 OK\r\nContent-Length: 300000\r\n\r\n";
            stream.get_mut().write_all(head.as_bytes()).await
        };
        let policy = policy()?;
        let mut pool = DnsProcPool::new(2);
        let http = client(&policy);
        let (served, result) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(
                serve,
                fetch_kind(&http, &mut pool, options(&url), ResponseKind::Webseed)
            )
        })
        .await?;
        served?;
        assert!(result.is_err());
        Ok(())
    })
}

#[test]
fn webseed_fails_fast_on_http_200_with_small_body() -> TestResult {
    runtime()?.block_on(async {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let url = format!("http://{}/small", listener.local_addr()?);
        let serve = async {
            let (stream, _) = listener.accept().await?;
            let mut stream = BufReader::new(stream);
            read_request(&mut stream).await?;
            let head = "HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\nabcd";
            stream.get_mut().write_all(head.as_bytes()).await
        };
        let policy = policy()?;
        let mut pool = DnsProcPool::new(2);
        let http = client(&policy);
        let (served, result) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(
                serve,
                fetch_kind(&http, &mut pool, options(&url), ResponseKind::Webseed)
            )
        })
        .await?;
        served?;
        assert!(result.is_err());
        Ok(())
    })
}
