use std::error::Error;
use std::io::{self, ErrorKind};
use std::time::Duration;

use http::header::{AUTHORIZATION, REFERER};
use http::{HeaderMap, HeaderValue};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tr_codec::CodecError;

use super::{ByteRange, FetchOptions, fetch_kind, fetch_kind_keepalive, parse_cookies_txt};
use crate::error::EngineError;
use crate::net::http_caps::ResponseKind;
use crate::net::http_client::HttpClient;
use crate::net::http_pool::KeepAlive;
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

async fn read_request(stream: &mut BufReader<TcpStream>) -> io::Result<String> {
    let mut raw = String::new();
    loop {
        let before = raw.len();
        if stream.read_line(&mut raw).await? == 0 {
            return Err(ErrorKind::UnexpectedEof.into());
        }
        if raw.get(before..) == Some("\r\n") {
            return Ok(raw);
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
fn fetch_kind_enforces_the_kind_cap() -> TestResult {
    runtime()?.block_on(async {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let url = format!("http://{}/big", listener.local_addr()?);
        let serve = async {
            let (stream, _) = listener.accept().await?;
            let mut stream = BufReader::new(stream);
            read_request(&mut stream).await?;
            let head = "HTTP/1.1 206 Partial Content\r\nContent-Length: 1048577\r\n\r\n";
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
        assert!(matches!(
            result,
            Err(EngineError::Codec(CodecError::TooLarge { max }))
                if max == ResponseKind::Webseed.cap()
        ));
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
        assert!(matches!(
            result,
            Err(EngineError::Io(ref error)) if error.kind() == ErrorKind::InvalidData
        ));
        Ok(())
    })
}

#[test]
fn outbound_requests_send_transmission_user_agent_and_accept() -> TestResult {
    runtime()?.block_on(async {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let url = format!("http://{}/ua", listener.local_addr()?);
        let serve = async {
            let (stream, _) = listener.accept().await?;
            let mut stream = BufReader::new(stream);
            let raw = read_request(&mut stream).await?;
            stream
                .get_mut()
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
                .await?;
            Ok::<_, io::Error>(raw)
        };
        let policy = policy()?;
        let mut pool = DnsProcPool::new(2);
        let http = client(&policy);
        let (raw, result) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(
                serve,
                fetch_kind(&http, &mut pool, options(&url), ResponseKind::General)
            )
        })
        .await?;
        let raw = raw?;
        assert!(
            raw.contains("\r\nuser-agent: Transmission/4.1.4\r\n"),
            "{raw}"
        );
        assert!(raw.contains("\r\naccept: */*\r\n"), "{raw}");
        assert_eq!(result?.body().as_slice(), b"ok");
        Ok(())
    })
}

#[test]
fn fetch_kind_keepalive_reuses_socket_follows_redirects_and_enforces_cap() -> TestResult {
    runtime()?.block_on(async {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let authority = listener.local_addr()?;
        let (done_tx, done_rx) = tokio::sync::oneshot::channel::<()>();
        let serve = async {
            let (stream, _) = listener.accept().await?;
            let mut stream = BufReader::new(stream);
            let mut requests = Vec::new();
            for body in [b"one".as_slice(), b"two"] {
                requests.push(read_request(&mut stream).await?);
                let head = format!(
                    "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\n\r\n",
                    body.len()
                );
                stream.get_mut().write_all(head.as_bytes()).await?;
                stream.get_mut().write_all(body).await?;
            }
            let (redir, _) = listener.accept().await?;
            let mut redir = BufReader::new(redir);
            requests.push(read_request(&mut redir).await?);
            let moved = concat!(
                "HTTP/1.1 302 Found\r\nLocation: /next\r\n",
                "Content-Length: 0\r\nConnection: close\r\n\r\n"
            );
            redir.get_mut().write_all(moved.as_bytes()).await?;
            let (hop2, _) = listener.accept().await?;
            let mut hop2 = BufReader::new(hop2);
            requests.push(read_request(&mut hop2).await?);
            hop2.get_mut()
                .write_all(b"HTTP/1.1 206 Partial Content\r\nContent-Length: 3\r\n\r\nyes")
                .await?;
            let (big, _) = listener.accept().await?;
            let mut big = BufReader::new(big);
            read_request(&mut big).await?;
            big.get_mut()
                .write_all(b"HTTP/1.1 206 Partial Content\r\nContent-Length: 1048577\r\n\r\n")
                .await?;
            let _ = done_rx.await;
            Ok::<_, io::Error>(requests)
        };
        let policy = policy()?;
        let http = client(&policy);
        let cookies = parse_cookies_txt("127.0.0.1\tFALSE\t/\tFALSE\t0\tsid\tval");
        let (mut pool, mut idle) = (DnsProcPool::new(2), KeepAlive::default());
        let fetch = async {
            let url = format!("http://{authority}/piece");
            let mut bodies = Vec::new();
            for _ in 0..2 {
                let mut opts = options(&url);
                opts.range = Some(ByteRange {
                    start: 0,
                    end_inclusive: 2,
                });
                let resp =
                    fetch_kind_keepalive(&http, &mut pool, &mut idle, opts, ResponseKind::Webseed)
                        .await?;
                bodies.push(resp.body().as_slice().to_vec());
                assert_eq!(idle.idle_len(), 1);
            }
            let mut redir_idle = KeepAlive::default();
            let redir_url = format!("http://{authority}/redir");
            let mut opts = options(&redir_url);
            opts.range = Some(ByteRange {
                start: 0,
                end_inclusive: 2,
            });
            opts.cookies = &cookies;
            opts.headers
                .insert(AUTHORIZATION, HeaderValue::from_static("Basic tok"));
            opts.headers
                .insert(REFERER, HeaderValue::from_static("https://ref.test"));
            let hopped = fetch_kind_keepalive(
                &http,
                &mut pool,
                &mut redir_idle,
                opts,
                ResponseKind::Webseed,
            )
            .await?;
            assert_eq!(hopped.body().as_slice(), b"yes");
            assert_eq!(redir_idle.idle_len(), 1);
            let mut cap_idle = KeepAlive::default();
            let big_url = format!("http://{authority}/big");
            let oversized = fetch_kind_keepalive(
                &http,
                &mut pool,
                &mut cap_idle,
                options(&big_url),
                ResponseKind::Webseed,
            )
            .await;
            assert!(matches!(
                oversized,
                Err(EngineError::Codec(CodecError::TooLarge { max }))
                    if max == ResponseKind::Webseed.cap()
            ));
            assert_eq!(cap_idle.idle_len(), 0);
            let _ = done_tx.send(());
            Ok::<_, EngineError>(bodies)
        };
        let (requests, bodies) =
            tokio::time::timeout(Duration::from_secs(5), async { tokio::join!(serve, fetch) })
                .await?;
        let requests = requests?;
        assert_eq!(bodies?, [b"one".to_vec(), b"two".to_vec()]);
        for req in &requests {
            assert!(req.contains("\r\nuser-agent: Transmission/4.1.4\r\n"));
            assert!(req.contains("\r\naccept: */*\r\n"));
        }
        let hop1 = requests.get(2).ok_or("missing hop1")?.to_ascii_lowercase();
        let hop2 = requests.get(3).ok_or("missing hop2")?.to_ascii_lowercase();
        assert!(hop1.contains("authorization: basic tok\r\n"));
        assert!(hop1.contains("cookie: sid=val\r\n"));
        assert!(!hop1.contains("referer:"));
        assert!(hop2.contains("range: bytes=0-2\r\n"));
        for secret in ["authorization:", "cookie:", "referer:"] {
            assert!(!hop2.contains(secret), "{secret}");
        }
        Ok(())
    })
}
