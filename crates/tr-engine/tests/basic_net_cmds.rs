#![forbid(unsafe_code)]

use std::error::Error;
use std::io;
use std::net::Ipv6Addr;
use std::time::{Duration, Instant};

use http::HeaderMap;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time::timeout;
use tr_codec::bitfield::Bitfield;
use tr_codec::metainfo::{TorrentFile, ensure_unique_paths, is_subpath_sanitized, parse_magnet};
use tr_codec::tzif::LocalZone;
use tr_engine::bandwidth::{
    AltSpeeds, BandwidthTree, Direction, Limits, PeerKey, TorrentBandwidth, TorrentKey,
};
use tr_engine::net::http_caps::ResponseKind;
use tr_engine::net::http_client::HttpClient;
use tr_engine::net::http_fetch::{FetchOptions, fetch_kind};
use tr_engine::net::proxy::ProxyConfig;
use tr_engine::net::ssrf::SsrfPolicy;
use tr_engine::peer::PeerConnectionId;
use tr_engine::peer::choke::{ChokeDecision, ChokePeerInput, ChokeScheduler, RechokeConfig};
use tr_engine::seams::{EnvMode, PrivacyProfile};
use tr_engine::spawner::DnsProcPool;
use tr_engine::torrent::magnet_dl::MagnetDownload;
use tr_engine::{ClockMode, EngineError, ManualClock, RngMode};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;
const TIMEOUT: Duration = Duration::from_secs(5);
const INFO_HASH_HEX: &str = "0123456789abcdef0123456789abcdef01234567";

fn policy() -> TestResult<SsrfPolicy> {
    let env = EnvMode::Fixed(Default::default());
    Ok(SsrfPolicy::new(COMPAT, Some(true), false, 9091, &env)?)
}

fn file(path: &str) -> TorrentFile {
    let path = path.to_owned();
    TorrentFile {
        path,
        length: 1,
        begin_piece: 0,
        end_piece: 1,
        is_pad: false,
    }
}

#[tokio::test(flavor = "current_thread")]
async fn socks5h_encodes_an_ipv6_literal_as_atyp_4() -> TestResult {
    let proxy = ProxyConfig::parse("socks5h://relay.test:1080")?;
    let (mut client, mut mock) = tokio::io::duplex(256);
    let dial = async move { proxy.handshake(&mut client, "2001:db8::1", 443).await };
    let socks = async move {
        let mut greeting = [0u8; 3];
        mock.read_exact(&mut greeting).await?;
        assert_eq!(greeting, [5, 1, 0]);
        mock.write_all(&[5, 0]).await?;
        // VER CMD RSV ATYP + 16-byte address + 2-byte port.
        let mut request = [0u8; 22];
        mock.read_exact(&mut request).await?;
        assert_eq!(request.first(), Some(&5));
        let address = "2001:db8::1".parse::<Ipv6Addr>()?.octets();
        assert_eq!(request.get(1..4), Some([1u8, 0, 4].as_slice()));
        assert_eq!(request.get(4..20), Some(address.as_slice()));
        assert_eq!(request.get(20..22), Some(443u16.to_be_bytes().as_slice()));
        mock.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]).await?;
        Ok::<(), Box<dyn Error>>(())
    };
    let (dial, socks) = timeout(TIMEOUT, async { tokio::join!(dial, socks) }).await?;
    dial?;
    socks?;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn webseed_200_ok_is_rejected_before_reading_a_64_mib_body() -> TestResult {
    assert_eq!(ResponseKind::Webseed.cap(), 256 << 10);
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/whole", listener.local_addr()?);
    let policy = policy()?;
    let client = HttpClient {
        tls: None,
        proxy: None,
        policy: &policy,
        bind: None,
        ipv6_enabled: false,
        timeout: TIMEOUT,
    };
    let options = FetchOptions {
        url: &url,
        headers: HeaderMap::new(),
        range: None,
        cookies: &[],
        profile: COMPAT,
        now_unix: 1,
    };
    let (done_tx, done_rx) = tokio::sync::oneshot::channel();
    let serve = async {
        let (mut stream, _) = listener.accept().await?;
        let mut buf = [0u8; 1024];
        // Read until the request head ends, then send a 200 with a 64 MiB claim and no body.
        let mut seen = Vec::new();
        while !seen.ends_with(b"\r\n\r\n") {
            let n = stream.read(&mut buf).await?;
            if n == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            if let Some(chunk) = buf.get(..n) {
                seen.extend_from_slice(chunk);
            }
        }
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 67108864\r\n\r\n")
            .await?;
        // Hold the socket open until fetch completes and signals done, or timeout.
        let _ = timeout(TIMEOUT, done_rx).await;
        Ok::<(), io::Error>(())
    };
    let fetching = async {
        let mut dns = DnsProcPool::new(2);
        let started = Instant::now();
        let result = fetch_kind(&client, &mut dns, options, ResponseKind::Webseed).await;
        let _ = done_tx.send(());
        (result, started.elapsed())
    };
    let ((result, elapsed), served) =
        timeout(TIMEOUT * 2, async { tokio::join!(fetching, serve) }).await?;
    served?;
    assert!(matches!(
        result,
        Err(EngineError::Io(ref e))
            if e.kind() == io::ErrorKind::InvalidData && e.to_string().contains("HTTP 200")
    ));
    assert!(elapsed < TIMEOUT);
    Ok(())
}

#[test]
fn ensure_unique_paths_rejects_case_folded_duplicates() {
    assert!(ensure_unique_paths(&[file("Foo.txt"), file("foo.txt")]).is_err());
    assert!(ensure_unique_paths(&[file("Foo.txt"), file("bar.txt")]).is_ok());
    assert!(!is_subpath_sanitized("/etc/passwd", false));
    assert!(is_subpath_sanitized("dir/file.txt", false));
}

#[test]
fn bep3_non_zero_spare_bitfield_bits_are_rejected() -> TestResult {
    // 3 pieces occupy the high bits of one byte; the low 5 bits are spare.
    let mut field = Bitfield::new(3);
    assert!(field.set_raw(&[0b1110_0001]).is_err());
    field.set_raw(&[0b1110_0000])?;
    assert!(field.test(0) && field.test(1) && field.test(2));
    Ok(())
}

#[test]
fn magnet_metadata_size_outside_range_is_rejected() -> TestResult {
    let magnet = parse_magnet(&format!("magnet:?xt=urn:btih:{INFO_HASH_HEX}"))?;
    assert!(MagnetDownload::new(magnet.clone(), 0).is_err());
    assert!(MagnetDownload::new(magnet.clone(), usize::MAX).is_err());
    assert!(MagnetDownload::new(magnet, 16_384).is_ok());
    Ok(())
}

#[test]
fn alt_speed_zero_kbps_grants_no_bytes() -> TestResult {
    let clock = ClockMode::Manual(ManualClock::new(0));
    let mut alt = AltSpeeds::new(LocalZone::utc());
    alt.set_speed_limits(0, 0);
    alt.set_active(true, &clock);
    let limit = alt.active_limit(Direction::Download, Limits::default());
    assert_eq!(limit, Some(0));
    let mut tree = BandwidthTree::default();
    tree.session = Limits {
        download: limit,
        upload: limit,
    };
    let torrent = TorrentBandwidth {
        honors_session_limits: true,
        ..TorrentBandwidth::default()
    };
    tree.put_torrent(TorrentKey(1), torrent);
    tree.set_peer_torrent(PeerKey(1), TorrentKey(1));
    let grants = tree.grant_pulse(Direction::Download, 500, &mut RngMode::Seeded(1));
    assert_eq!(grants.iter().map(|g| g.bytes).sum::<u64>(), 0);
    Ok(())
}

#[test]
fn per_torrent_choke_slots_are_isolated() {
    let peers = |base: u64| -> Vec<ChokePeerInput> {
        (0..3)
            .map(|n| ChokePeerInput {
                id: PeerConnectionId(base + n),
                rate: 1000 - n,
                is_interested: true,
                was_choked: true,
                is_upload_only: false,
            })
            .collect()
    };
    let cfg = RechokeConfig {
        upload_slots: 1,
        ..RechokeConfig::default()
    };
    let (mut sched_a, mut sched_b) = (ChokeScheduler::new(1), ChokeScheduler::new(2));
    let out_a = sched_a.rechoke_uploads(&peers(0), cfg, 0);
    let out_b = sched_b.rechoke_uploads(&peers(100), cfg, 0);
    let regular = |out: &[ChokeDecision]| -> Vec<PeerConnectionId> {
        out.iter()
            .filter(|d| !d.choke && !d.optimistic)
            .map(|d| d.peer)
            .collect()
    };
    let opt = |out: &[ChokeDecision]| -> Option<PeerConnectionId> {
        out.iter()
            .find_map(|d| (!d.choke && d.optimistic).then_some(d.peer))
    };
    assert_eq!(regular(&out_a), vec![PeerConnectionId(0)]);
    assert_eq!(regular(&out_b), vec![PeerConnectionId(100)]);
    let opt_a = opt(&out_a);
    let opt_b = opt(&out_b);
    assert!(opt_a.is_some_and(|p| p.0 == 1 || p.0 == 2));
    assert!(opt_b.is_some_and(|p| p.0 == 101 || p.0 == 102));

    // Rotating torrent B across passes does not disturb torrent A's immune optimistic slot.
    for pass in 1..=6i64 {
        let _ = sched_b.rechoke_uploads(&peers(100), cfg, pass * 10_000);
    }
    let next_a = sched_a.rechoke_uploads(&peers(0), cfg, 10_000);
    assert_eq!(opt(&next_a), opt_a);
}
