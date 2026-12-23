use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::{Duration, Instant};

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tr_codec::PeerId;
use tr_codec::wire::tracker_dht::{UdpAnnounceReq, UdpResponse};

use super::{STRICT, TestResult, hash};
use crate::discovery::announcer::AnnounceEvent;
use crate::discovery::tracker_http::{
    AnnounceRequest, TrackerHttp, announce_url, parse_announce, parse_scrape, scrape_url,
};
use crate::discovery::tracker_udp::{TrackerRequest, UdpFailure, UdpOptions, UdpTracker};
use crate::error::EngineError;
use crate::net::http_client::HttpClient;
use crate::net::ssrf::SsrfPolicy;
use crate::net::udp_mux::UdpTx;
use crate::net::{FamilyPolicy, IpFamily};
use crate::seams::{EnvMode, PrivacyProfile, RngMode};
use crate::spawner::DnsProcPool;

const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;

fn http_request() -> AnnounceRequest<'static> {
    AnnounceRequest {
        info_hash: hash(0xff),
        peer_id: *b"-TR4140-abcdefghijkl",
        port: 51413,
        uploaded: 9,
        downloaded: 31,
        left: 5,
        corrupt: 2,
        key: 0x1212,
        num_want: 80,
        event: AnnounceEvent::Started,
        partial_seed: false,
        require_crypto: true,
        ipv4: Some(Ipv4Addr::new(192, 0, 2, 31)),
        ipv6: Some(Ipv6Addr::LOCALHOST),
        tracker_id: Some("token"),
    }
}

#[test]
fn tracker_http_query_policy_and_scrape_response_fixture() -> TestResult {
    let url = "https://tracker.test/announce?passkey=secret";
    let compat = announce_url(url, &http_request(), COMPAT)?;
    let strict = announce_url(url, &http_request(), STRICT)?;
    assert!(compat.starts_with(&format!("{url}&info_hash={}", "%FF".repeat(20))));
    assert!(compat.contains("&ipv4=192.0.2.31"));
    assert!(compat.contains("&ipv6=%3A%3A1"));
    assert!(!strict.contains("&ipv4=") && !strict.contains("&ipv6="));
    assert!(strict.contains("&requirecrypto=1"));
    assert!(strict.contains("&event=started"));
    assert!(strict.contains("&trackerid=token"));
    assert_eq!(
        scrape_url("https://tracker.test/scrape?k=1", &[hash(b'b')])?,
        format!(
            "https://tracker.test/scrape?k=1&info_hash={}",
            "b".repeat(20)
        )
    );
    let body = b"d5:filesd20:bbbbbbbbbbbbbbbbbbbbd8:completei3e10:downloadedi4e10:incompletei2eee5:flagsd20:min_request_intervali30eee";
    let scrape = parse_scrape(body)?;
    let row = scrape.files.get(&hash(b'b')).ok_or("scrape row")?;
    assert_eq!(
        (
            row.complete,
            row.downloaded,
            row.incomplete,
            scrape.min_interval
        ),
        (Some(3), Some(4), Some(2), Some(30))
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn tracker_http_announce_roundtrip_against_loopback() -> TestResult {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let url = format!("http://{}/announce", listener.local_addr()?);
    let env = EnvMode::Fixed(Default::default());
    let policy = SsrfPolicy::new(COMPAT, Some(true), true, 0, &env)?;
    let client = HttpClient {
        tls: None,
        proxy: None,
        policy: &policy,
        bind: None,
        ipv6_enabled: false,
        timeout: Duration::from_secs(2),
    };
    let tracker = TrackerHttp {
        client: &client,
        profile: COMPAT,
        cookies: &[],
        now_unix: 100,
    };
    const BODY: &[u8] =
        b"d8:intervali120e5:peers6:\xc0\x00\x02\x09\x1a\xe16:peers618:\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x1a\xe1e";
    let server = async {
        let (stream, _) = listener.accept().await?;
        let mut stream = BufReader::new(stream);
        let mut first = String::new();
        stream.read_line(&mut first).await?;
        loop {
            let mut header = String::new();
            if stream.read_line(&mut header).await? == 0 || header == "\r\n" {
                break;
            }
        }
        let body = BODY;
        let header = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(header.as_bytes()).await?;
        stream.write_all(body).await?;
        Ok::<_, std::io::Error>(first)
    };
    let mut pool = DnsProcPool::new(2);
    let req = http_request();
    let (sent, response) = tokio::time::timeout(Duration::from_secs(3), async {
        tokio::join!(server, tracker.announce(&mut pool, &url, &req))
    })
    .await?;
    assert!(sent?.starts_with("GET /announce?info_hash=%FF"));
    let response = response?;
    assert_eq!(response.interval, Some(120));
    assert!(response.peers6.is_empty());
    assert_eq!(
        parse_announce(BODY, true)?.peers6,
        [SocketAddr::from((Ipv6Addr::LOCALHOST, 6881))]
    );
    assert_eq!(response.peers, [SocketAddr::from(([192, 0, 2, 9], 6881))]);
    Ok(())
}

fn word(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_be_bytes(
        bytes.get(offset..offset.checked_add(4)?)?.try_into().ok()?,
    ))
}

#[test]
fn udp_tracker_connect_announce_single_send_and_family_failure_isolation() -> TestResult {
    let (tx, mut rx) = UdpTx::channel();
    let mut tracker = UdpTracker::default();
    let mut rng = RngMode::Seeded(24);
    let ipv4 = SocketAddr::from(([192, 0, 2, 9], 6969));
    let ipv6 = SocketAddr::from((Ipv6Addr::LOCALHOST, 6969));
    let now = Instant::now();
    let request = TrackerRequest::Announce(UdpAnnounceReq {
        conn_id: 0,
        tid: 0,
        info_hash: hash(4),
        peer_id: PeerId(*b"-TR4140-abcdefghijkl"),
        down: 10,
        left: 12,
        up: 31,
        event: AnnounceEvent::Started,
        ip_v4: 0,
        key: 9,
        num_want: 80,
        port: 51413,
    });
    let opts = UdpOptions {
        family: FamilyPolicy::DualStack,
        profile: COMPAT,
        proxied: true,
        now,
    };
    let transaction = tracker.begin(&tx, &mut rng, ipv4, request.clone(), opts)?;
    let connect = rx.try_recv()?;
    assert_eq!(connect.destination, ipv4);
    assert_eq!(connect.payload.len(), 16);
    assert_eq!(word(&connect.payload, 8), Some(0));
    let connect_tid = word(&connect.payload, 12).ok_or("connect transaction")?;
    let connect_reply = [0_u32, connect_tid, 0, 17]
        .into_iter()
        .flat_map(u32::to_be_bytes)
        .collect::<Vec<_>>();
    assert!(tracker.receive(&tx, ipv4, &connect_reply, now).is_none());
    let announce = rx.try_recv()?;
    assert_eq!(announce.payload.len(), 98);
    assert_eq!(word(&announce.payload, 8), Some(1));
    assert_eq!(word(&announce.payload, 12), Some(transaction));
    let response = [1_u32, transaction, 120, 2, 3]
        .into_iter()
        .flat_map(u32::to_be_bytes)
        .collect::<Vec<_>>();
    let complete = tracker
        .receive(&tx, ipv4, &response, now)
        .ok_or("announce completion")?;
    assert_eq!(complete.transaction, transaction);
    assert!(matches!(
        complete.result,
        Ok(UdpResponse::Announce { interval: 120, .. })
    ));
    let scrape = TrackerRequest::Scrape(vec![hash(4)]);
    tracker.begin(
        &tx,
        &mut rng,
        ipv6,
        scrape,
        UdpOptions {
            family: FamilyPolicy::DualStack,
            profile: COMPAT,
            proxied: false,
            now,
        },
    )?;
    assert_eq!(rx.try_recv()?.destination, ipv6);
    let expired = tracker.expire(now + Duration::from_secs(30));
    assert_eq!(expired.len(), 1);
    assert!(matches!(
        tracker.failure(IpFamily::V6),
        Some(UdpFailure::Timeout)
    ));
    assert!(tracker.failure(IpFamily::V4).is_none());
    assert!(rx.try_recv().is_err());
    // The cached IPv4 connection starts directly in announce/scrape. Exercise both
    // the maintenance expiry and a late datagram racing that expiry.
    let later = now + Duration::from_secs(31);
    let opts = UdpOptions { now: later, ..opts };
    tracker.begin(&tx, &mut rng, ipv4, request, opts)?;
    let scrape = TrackerRequest::Scrape(vec![hash(4)]);
    tracker.arm_fallback(ipv4, scrape.clone(), vec![ipv6]);
    let tid = tracker.begin(&tx, &mut rng, ipv4, scrape, opts)?;
    assert_eq!(word(&rx.try_recv()?.payload, 8), Some(1));
    assert_eq!(word(&rx.try_recv()?.payload, 8), Some(2));
    let reply = [2_u32, tid, 1, 2, 3]
        .into_iter()
        .flat_map(u32::to_be_bytes)
        .collect::<Vec<_>>();
    let deadline = later + Duration::from_secs(30);
    let late = tracker
        .receive(&tx, ipv4, &reply, deadline)
        .ok_or("late scrape")?;
    assert!(matches!(late.result, Err(UdpFailure::Timeout)));
    let (_, remaining) = late.fallback.ok_or("late scrape should allow fallback")?;
    assert_eq!(remaining, [ipv6]);
    assert!(tracker.receive(&tx, ipv4, &reply, deadline).is_none());
    let mut tel = crate::stats::telemetry::Telemetry::default();
    tracker.drain_timeouts(&mut tel);
    assert_eq!(tel.discovery.tracker_udp_timeouts_by_phase, [1, 0, 1]);
    assert_eq!(tracker.expire(later + Duration::from_secs(45)).len(), 1);
    tracker.drain_timeouts(&mut tel);
    tracker.drain_timeouts(&mut tel);
    assert_eq!(tel.discovery.tracker_udp_timeouts_by_phase, [1, 1, 1]);
    let denied = tracker.begin(
        &tx,
        &mut rng,
        ipv4,
        TrackerRequest::Scrape(vec![hash(4)]),
        UdpOptions {
            family: FamilyPolicy::V4Only,
            profile: STRICT,
            proxied: true,
            now,
        },
    );
    assert!(matches!(denied, Err(EngineError::PrivacyBlocked(_))));
    assert!(rx.try_recv().is_err());
    Ok(())
}
