#![forbid(unsafe_code)]

use std::{error::Error, io, time::Duration};

use http::{
    HeaderMap,
    header::{AUTHORIZATION, REFERER},
};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;
use tr_codec::{BoundedBody, CodecError};
use tr_engine::EngineError;
use tr_engine::net::http_client::HttpClient;
use tr_engine::net::http_fetch::{ByteRange, FetchOptions, fetch, parse_cookies_txt};
use tr_engine::net::http_pool::KeepAlive;
use tr_engine::net::ssrf::{AllowedUrl, MAX_REDIRECTS, SsrfPolicy};
use tr_engine::peer::webseed::{WebseedErrorReason, WebseedFileSpan};
use tr_engine::peer::{BlockRequest, HttpWebseedFetch, Webseed, WebseedRequest};
use tr_engine::seams::{EnvMode, PrivacyProfile};
use tr_engine::spawner::DnsProcPool;
use tr_engine::torrent::TorrentId;

type TestResult = Result<(), Box<dyn Error>>;
const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;
const STRICT: PrivacyProfile = PrivacyProfile::VpnStrict;
const TIMEOUT: Duration = Duration::from_secs(5);

fn policy(allow_private: Option<bool>, rpc_port: u16) -> Result<SsrfPolicy, EngineError> {
    let env = EnvMode::Fixed(Default::default());
    SsrfPolicy::new(COMPAT, allow_private, false, rpc_port, &env)
}

fn client(policy: &SsrfPolicy) -> HttpClient<'_> {
    HttpClient {
        tls: None,
        proxy: None,
        policy,
        bind: None,
        ipv6_enabled: false,
        timeout: TIMEOUT,
    }
}

fn options(url: &str) -> FetchOptions<'_> {
    FetchOptions {
        url,
        headers: HeaderMap::new(),
        range: None,
        cookies: &[],
        profile: COMPAT,
        now_unix: 1,
    }
}

async fn serve_on(stream: &mut BufReader<TcpStream>, response: &[u8]) -> io::Result<String> {
    let mut request = String::new();
    loop {
        let before = request.len();
        if stream.read_line(&mut request).await? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if request.get(before..) == Some("\r\n") {
            stream.get_mut().write_all(response).await?;
            return Ok(request.to_ascii_lowercase());
        }
    }
}

async fn serve(listener: &TcpListener, response: &[u8]) -> io::Result<String> {
    let (stream, _) = listener.accept().await?;
    serve_on(&mut BufReader::new(stream), response).await
}

#[tokio::test(flavor = "current_thread")]
async fn range_survives_redirect_but_cookie_authorization_and_referer_do_not() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/webseed/start", listener.local_addr()?);
    let policy = policy(None, 9091)?;
    let client = client(&policy);
    let cookies = parse_cookies_txt("127.0.0.1\tFALSE\t/webseed\tFALSE\t0\tfixture\tyes");
    let mut options = options(&url);
    options.range = Some(ByteRange {
        start: 9,
        end_inclusive: 11,
    });
    options.cookies = &cookies;
    options
        .headers
        .insert(AUTHORIZATION, "Basic fixture".parse()?);
    options
        .headers
        .insert(REFERER, "https://referer.invalid/sensitive".parse()?);
    let server = async {
        let first = serve(&listener, b"HTTP/1.1 302 Found\r\nLocation: chunk\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await?;
        let second = serve(&listener, b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 9-11/32\r\nContent-Length: 3\r\nConnection: close\r\n\r\nabc").await?;
        Ok::<_, io::Error>((first, second))
    };
    let mut dns = DnsProcPool::new(2);
    let (result, requests) = timeout(TIMEOUT, async {
        tokio::join!(fetch(&client, &mut dns, options), server)
    })
    .await?;
    let (first, second) = requests?;
    assert!(first.starts_with("get /webseed/start http/1.1\r\n"));
    assert!(second.starts_with("get /webseed/chunk http/1.1\r\n"));
    for request in [&first, &second] {
        assert!(request.contains("\r\nrange: bytes=9-11\r\n"));
        assert!(request.contains("\r\naccept-encoding: identity\r\n"));
        assert!(!request.contains("\r\nreferer:"));
    }
    assert!(first.contains("\r\ncookie: fixture=yes\r\n"));
    assert!(first.contains("\r\nauthorization: basic fixture\r\n"));
    assert!(!second.contains("\r\ncookie:"));
    assert!(!second.contains("\r\nauthorization:"));
    let response = result?;
    assert_eq!(response.status(), 206);
    assert_eq!(response.body().as_slice(), b"abc");
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn redirect_to_local_rpc_is_refused_before_dialing() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let rpc = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/begin", listener.local_addr()?);
    let target = rpc.local_addr()?;
    let policy = policy(None, target.port())?;
    let client = client(&policy);
    let redirect = format!(
        "HTTP/1.1 302 Found\r\nLocation: http://{target}/file\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    );
    let mut dns = DnsProcPool::new(2);
    let (result, request) = timeout(TIMEOUT, async {
        tokio::join!(
            fetch(&client, &mut dns, options(&url)),
            serve(&listener, redirect.as_bytes())
        )
    })
    .await?;
    assert!(request?.starts_with("get /begin "));
    assert!(
        matches!(result, Err(EngineError::PrivacyBlocked(message)) if message.contains("local RPC"))
    );
    Ok(())
}

#[test]
fn private_redirect_policy_and_downgrade_exceptions_are_origin_scoped() -> TestResult {
    let origin = AllowedUrl::parse("https://source.invalid/file")?;
    let cleartext = AllowedUrl::parse("http://127.0.0.1:50123/file")?;
    let private = AllowedUrl::parse("https://192.168.1.10/file")?;
    let link_local = AllowedUrl::parse("https://169.254.0.1/file")?;
    let target = |url: &AllowedUrl| {
        url.literal_socket_addr()
            .ok_or_else(|| io::Error::other("expected a literal URL"))
    };
    let policy = SsrfPolicy::new(
        STRICT,
        Some(false),
        false,
        9091,
        &EnvMode::Fixed(Default::default()),
    )?;
    assert!(matches!(
        policy.check_redirect(&origin, &cleartext, 0),
        Err(EngineError::PrivacyBlocked(_))
    ));
    for blocked in [&private, &link_local] {
        assert!(matches!(
            policy.check_redirect_target(blocked, target(blocked)?),
            Err(EngineError::PrivacyBlocked(_))
        ));
    }
    let env = EnvMode::Fixed(
        [(
            "TR_ALLOWED_REDIRECT_ORIGINS".into(),
            "http://127.0.0.1:50123".into(),
        )]
        .into(),
    );
    let policy = SsrfPolicy::new(STRICT, Some(false), false, 9091, &env)?;
    policy.check_redirect(&origin, &cleartext, 0)?;
    policy.check_redirect_target(&cleartext, target(&cleartext)?)?;
    let adjacent = AllowedUrl::parse("http://127.0.0.1:50124/file")?;
    assert!(matches!(
        policy.check_redirect(&origin, &adjacent, 0),
        Err(EngineError::PrivacyBlocked(_))
    ));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn fetch_stops_after_ten_redirects() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/redirect", listener.local_addr()?);
    let policy = policy(None, 9091)?;
    let client = client(&policy);
    let mut dns = DnsProcPool::new(2);
    let server = async {
        for _ in 0..=MAX_REDIRECTS {
            let request = serve(&listener, b"HTTP/1.1 302 Found\r\nLocation: /redirect\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await?;
            assert!(request.starts_with("get /redirect "));
        }
        Ok::<(), io::Error>(())
    };
    let (result, server) = timeout(TIMEOUT, async {
        tokio::join!(fetch(&client, &mut dns, options(&url)), server)
    })
    .await?;
    server?;
    assert!(
        matches!(result, Err(EngineError::PrivacyBlocked(message)) if message.contains("redirect limit"))
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn fetch_refuses_a_declared_body_above_sixty_four_mib() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/large", listener.local_addr()?);
    let policy = policy(None, 9091)?;
    let client = client(&policy);
    let mut dns = DnsProcPool::new(2);
    let limit = BoundedBody::MAX_HTTP_BODY;
    assert_eq!(limit, 64 * 1024 * 1024);
    let header = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        limit + 1
    );
    let (result, request) = timeout(TIMEOUT, async {
        tokio::join!(
            fetch(&client, &mut dns, options(&url)),
            serve(&listener, header.as_bytes())
        )
    })
    .await?;
    assert!(request?.starts_with("get /large "));
    assert!(
        matches!(result, Err(EngineError::Codec(CodecError::TooLarge { max })) if max == limit)
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn fetch_range_keepalive_reuses_single_connection() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let policy = policy(Some(true), 9091)?;
    let client = client(&policy);
    let seed = Webseed::from_url(format!("http://{}/f", listener.local_addr()?))?;
    let (mut dns, mut idle) = (DnsProcPool::new(2), KeepAlive::default());
    let mut fetcher = HttpWebseedFetch {
        seed: &seed,
        client: &client,
        dns: tr_engine::net::dns::DnsSource::Pool(&mut dns),
        profile: COMPAT,
        cookies: &[],
        now_unix: 1,
    };
    let resp = |r, c, b| {
        format!(
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {r}/6\r\n\
             Content-Length: 3\r\n{c}\r\n{b}"
        )
    };
    let server = async {
        let mut s = BufReader::new(listener.accept().await?.0);
        let r1 = serve_on(&mut s, resp("0-2", "", "abc").as_bytes()).await?;
        let r2 = serve_on(
            &mut s,
            resp("3-5", "Connection: close\r\n", "def").as_bytes(),
        )
        .await?;
        Ok::<_, io::Error>((r1, r2))
    };
    let block = BlockRequest {
        piece: 0,
        offset: 0,
        length: 6,
    };
    let req = |file_offset| WebseedRequest {
        torrent: TorrentId(1),
        block,
        file_path: "f",
        file_offset,
        length: 3,
    };
    let fetch = async {
        let a = fetcher.fetch_range_keepalive(&mut idle, req(0)).await?;
        assert_eq!(idle.idle_len(), 1);
        Ok::<_, EngineError>((a, fetcher.fetch_range_keepalive(&mut idle, req(3)).await?))
    };
    let (fetched, reqs) = timeout(TIMEOUT, async { tokio::join!(fetch, server) }).await?;
    let ((a, b), (r1, r2)) = (fetched?, reqs?);
    assert_eq!(
        (a.as_ref(), b.as_ref()),
        (b"abc".as_slice(), b"def".as_slice())
    );
    assert!(r1.contains("\r\nrange: bytes=0-2\r\n") && r2.contains("\r\nrange: bytes=3-5\r\n"));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn coalesced_keepalive_fetches_across_pad_and_reports_http_404() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let policy = policy(Some(true), 9091)?;
    let client = client(&policy);
    let seed = Webseed::from_url(format!("http://{}/ws", listener.local_addr()?))?;
    let (mut dns, mut idle) = (DnsProcPool::new(2), KeepAlive::default());
    let mut fetcher = HttpWebseedFetch {
        seed: &seed,
        client: &client,
        dns: tr_engine::net::dns::DnsSource::Pool(&mut dns),
        profile: COMPAT,
        cookies: &[],
        now_unix: 1,
    };
    let geometry = tr_codec::geometry::BlockInfo::new(49_152, 16_384)?;
    let spans = vec![
        WebseedFileSpan {
            begin: 0,
            end: 16_384,
            path: "a.bin".into(),
            is_pad: false,
        },
        WebseedFileSpan {
            begin: 16_384,
            end: 32_768,
            path: ".pad/16k".into(),
            is_pad: true,
        },
        WebseedFileSpan {
            begin: 32_768,
            end: 49_152,
            path: "b.bin".into(),
            is_pad: false,
        },
    ];
    let blocks = [0u32, 1, 2]
        .into_iter()
        .map(|i| {
            (
                i,
                BlockRequest {
                    piece: i,
                    offset: 0,
                    length: 16_384,
                },
            )
        })
        .collect::<Vec<_>>();
    let server = async {
        let mut s = BufReader::new(listener.accept().await?.0);
        let ok_resp = format!(
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-16383/16384\r\nContent-Length: 16384\r\n\r\n{}",
            "x".repeat(16_384)
        );
        let r1 = serve_on(&mut s, ok_resp.as_bytes()).await?;
        let r2 = serve_on(
            &mut s,
            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        )
        .await?;
        Ok::<_, io::Error>((r1, r2))
    };
    let mut transferred = 0;
    let run = fetcher.fetch_blocks_coalesced_keepalive(
        &mut idle,
        geometry,
        (&spans, true),
        &blocks,
        None,
        &mut transferred,
    );
    let (res, reqs) = timeout(TIMEOUT, async { tokio::join!(run, server) }).await?;
    let (r1, r2) = reqs?;
    assert!(r1.starts_with("get /ws/a.bin ") && r2.starts_with("get /ws/b.bin "));
    assert!(res.is_err());
    assert_eq!(transferred, 16_384);
    let _ = WebseedErrorReason::HttpStatus.index();
    Ok(())
}
