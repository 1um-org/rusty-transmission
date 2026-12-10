#![forbid(unsafe_code)]

use std::error::Error;
use std::io;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::time::timeout;
use tr_codec::InfoHash;
use tr_codec::wire::tracker_dht::UdpEvent;
use tr_engine::EngineError;
use tr_engine::discovery::tracker_http::{AnnounceRequest, TrackerHttp};
use tr_engine::net::http_client::HttpClient;
use tr_engine::net::proxy::ProxyConfig;
use tr_engine::net::ssrf::SsrfPolicy;
use tr_engine::seams::{EnvMode, PrivacyProfile};
use tr_engine::spawner::DnsProcPool;

#[path = "../src/seams/temp_root.rs"]
mod temp_root;
#[path = "tracker_local/tls_tests.rs"]
mod tls_tests;
#[path = "tracker_local/udp_tests.rs"]
mod udp_tests;

type TestResult = Result<(), Box<dyn Error>>;
const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;
const STRICT: PrivacyProfile = PrivacyProfile::VpnStrict;
const TIMEOUT: Duration = Duration::from_secs(5);
const HASH: InfoHash = InfoHash::from_bytes([b'h'; 20]);
const PEER: [u8; 20] = *b"-TR4140-tracker-test";
const REPLY: &[u8] = b"d8:completei1e10:incompletei2e8:intervali60e5:peers0:e";

fn request() -> AnnounceRequest<'static> {
    AnnounceRequest {
        info_hash: HASH,
        peer_id: PEER,
        port: 51413,
        uploaded: 5,
        downloaded: 3,
        left: 2,
        corrupt: 0,
        key: 7,
        num_want: 80,
        event: UdpEvent::Started,
        partial_seed: false,
        require_crypto: false,
        ipv4: Some(Ipv4Addr::new(192, 0, 2, 1)),
        ipv6: Some(Ipv6Addr::LOCALHOST),
        tracker_id: None,
    }
}

fn policy() -> Result<SsrfPolicy, EngineError> {
    SsrfPolicy::new(
        COMPAT,
        None,
        false,
        9091,
        &EnvMode::Fixed(Default::default()),
    )
}

fn client(policy: &SsrfPolicy) -> HttpClient<'_> {
    HttpClient {
        tls: None,
        proxy: None,
        policy,
        bind: None,
        ipv6_enabled: true,
        timeout: TIMEOUT,
    }
}

fn tracker<'a, 'b>(client: &'a HttpClient<'b>, profile: PrivacyProfile) -> TrackerHttp<'a, 'b> {
    TrackerHttp {
        client,
        profile,
        cookies: &[],
        now_unix: 1,
    }
}

async fn serve_tracker(
    stream: impl AsyncRead + AsyncWrite + Unpin,
    body: &[u8],
) -> io::Result<String> {
    let mut stream = BufReader::new(stream);
    let mut request = String::new();
    loop {
        let before = request.len();
        if stream.read_line(&mut request).await? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if request.get(before..) == Some("\r\n") {
            break;
        }
    }
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.get_mut().write_all(response.as_bytes()).await?;
    stream.get_mut().write_all(body).await?;
    stream.get_mut().shutdown().await?;
    Ok(request)
}

#[tokio::test(flavor = "current_thread")]
async fn http_announce_sends_compat_ip_parameters_and_scrape_matches_by_hash() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let policy = policy()?;
    let client = client(&policy);
    let tracker = tracker(&client, COMPAT);
    let mut dns = DnsProcPool::new(2);
    let server = async {
        let announce = serve_tracker(listener.accept().await?.0, REPLY).await?;
        let scrape = serve_tracker(
            listener.accept().await?.0,
            b"d5:filesd20:hhhhhhhhhhhhhhhhhhhhd8:completei2e10:downloadedi3e10:incompletei4eeee",
        )
        .await?;
        Ok::<_, io::Error>((announce, scrape))
    };
    let fetch = async {
        let response = tracker
            .announce(
                &mut dns,
                &format!("http://{address}/announce?existing=yes"),
                &request(),
            )
            .await?;
        let scrape = tracker
            .scrape(&mut dns, &format!("http://{address}/scrape"), &[HASH])
            .await?;
        Ok::<_, EngineError>((response, scrape))
    };
    let (fetched, requests) = timeout(TIMEOUT, async { tokio::join!(fetch, server) }).await?;
    let (announce, scrape) = requests?;
    assert!(announce.starts_with(
        "GET /announce?existing=yes&info_hash=hhhhhhhhhhhhhhhhhhhh&peer_id=-TR4140-tracker-test"
    ));
    assert!(announce.contains("&ipv4=192.0.2.1&ipv6=%3A%3A1"));
    assert!(scrape.starts_with("GET /scrape?info_hash=hhhhhhhhhhhhhhhhhhhh HTTP/1.1"));
    let (announce, scrape) = fetched?;
    assert_eq!(announce.interval, Some(60));
    assert_eq!(announce.incomplete, Some(2));
    assert_eq!(
        scrape.files.get(&HASH).and_then(|stats| stats.downloaded),
        Some(3)
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn socks5h_sends_target_hostname_to_the_proxy() -> TestResult {
    const HOST: &str = "tracker.invalid";
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let proxy = ProxyConfig::parse(&format!("socks5h://{}", listener.local_addr()?))?;
    let policy = policy()?;
    let client = HttpClient {
        proxy: Some(&proxy),
        ..client(&policy)
    };
    let tracker = tracker(&client, COMPAT);
    let mock = async {
        let (mut stream, _) = listener.accept().await?;
        let mut methods = [0; 3];
        stream.read_exact(&mut methods).await?;
        assert_eq!(methods, [5, 1, 0]);
        stream.write_all(&[5, 0]).await?;
        let mut prefix = [0; 5];
        stream.read_exact(&mut prefix).await?;
        assert_eq!(prefix, [5, 1, 0, 3, HOST.len() as u8]);
        let mut host = vec![0; HOST.len()];
        stream.read_exact(&mut host).await?;
        assert_eq!(host, HOST.as_bytes());
        assert_eq!(stream.read_u16().await?, 80);
        stream.write_all(&[5, 0, 0, 1, 127, 0, 0, 1, 0, 0]).await?;
        serve_tracker(stream, REPLY).await
    };
    let mut dns = DnsProcPool::new(2);
    let request = request();
    let (result, mock) = timeout(TIMEOUT, async {
        tokio::join!(
            tracker.announce(&mut dns, "http://tracker.invalid/announce", &request),
            mock
        )
    })
    .await?;
    assert!(mock?.contains("\r\nhost: tracker.invalid\r\n"));
    assert_eq!(result?.complete, Some(1));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn failed_socks5h_handshake_does_not_fall_back_to_direct() -> TestResult {
    let target = TcpListener::bind("127.0.0.1:0").await?;
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await?;
    let proxy = ProxyConfig::parse(&format!("socks5h://{}", proxy_listener.local_addr()?))?;
    let policy = policy()?;
    let client = HttpClient {
        proxy: Some(&proxy),
        ..client(&policy)
    };
    let tracker = tracker(&client, COMPAT);
    let server = async {
        let (mut stream, _) = proxy_listener.accept().await?;
        let mut greeting = [0; 3];
        stream.read_exact(&mut greeting).await?;
        stream.write_all(&[5, 255]).await
    };
    let mut dns = DnsProcPool::new(2);
    let url = format!("http://{}/announce", target.local_addr()?);
    let request = request();
    let (result, proxy) = timeout(TIMEOUT, async {
        tokio::join!(tracker.announce(&mut dns, &url, &request), server)
    })
    .await?;
    proxy?;
    assert!(matches!(result, Err(EngineError::ProxyRejected(_))));
    assert!(
        timeout(Duration::from_millis(30), target.accept())
            .await
            .is_err()
    );
    Ok(())
}
