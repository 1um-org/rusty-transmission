#![forbid(unsafe_code)]

use std::error::Error;
use std::net::Ipv6Addr;
use std::time::{Duration, Instant};
use std::{fs, io};

use http::HeaderMap;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time::timeout;
use tr_codec::bitfield::Bitfield;
use tr_codec::json::{Value, parse};
use tr_codec::tzif::LocalZone;
use tr_engine::bandwidth::{
    AltSpeeds, BandwidthTree, Direction, Limits, PeerKey, TorrentBandwidth, TorrentKey,
};
use tr_engine::peer::PeerConnectionId;
use tr_engine::peer::choke::{ChokePeerInput, ChokeScheduler, RechokeConfig};
use tr_engine::{
    ClockMode, Engine, EngineSeams, ManualClock, RngMode, TorrentGetFormat, TorrentGetIds,
    TorrentGetReq, acquire_config_lock,
};
#[path = "hardening_chaos/common.rs"]
mod common;
use common::{Fixture, build, pattern};
use tr_codec::metainfo::{TorrentFile, ensure_unique_paths, is_subpath_sanitized, parse_magnet};
use tr_engine::net::http_caps::ResponseKind;
use tr_engine::net::http_client::HttpClient;
use tr_engine::net::http_fetch::{FetchOptions, fetch_kind};
use tr_engine::net::proxy::ProxyConfig;
use tr_engine::net::ssrf::SsrfPolicy;
use tr_engine::seams::{EnvMode, PrivacyProfile};
use tr_engine::spawner::DnsProcPool;
use tr_engine::torrent::magnet_dl::MagnetDownload;
type TestResult<T = ()> = Result<T, Box<dyn Error>>;
const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;
const TIMEOUT: Duration = Duration::from_secs(5);
const INFO_HASH_HEX: &str = "0123456789abcdef0123456789abcdef01234567";

fn policy() -> Result<SsrfPolicy, Box<dyn Error>> {
    Ok(SsrfPolicy::new(
        COMPAT,
        Some(true),
        false,
        9091,
        &EnvMode::Fixed(Default::default()),
    )?)
}

fn file(path: &str) -> TorrentFile {
    TorrentFile {
        path: path.to_owned(),
        length: 1,
        begin_piece: 0,
        end_piece: 1,
    }
}

// No public seam: dual-stack, vpn proxy, add_webseed, seed-to-seed.

#[tokio::test(flavor = "current_thread")]
async fn socks5h_encodes_an_ipv6_literal_as_atyp_4() -> TestResult {
    let proxy = ProxyConfig::parse("socks5h://relay.test:1080")?;
    let (mut client, mut mock) = tokio::io::duplex(256);
    let dial = async move { proxy.handshake(&mut client, "2001:db8::1", 443).await };
    let socks = async move {
        let mut greeting = [0u8; 3];
        mock.read_exact(&mut greeting).await?;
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
    assert!(result.is_err());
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
    assert!(MagnetDownload::new(magnet, usize::MAX).is_err());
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
    let unchoked = |seed: u64, base: u64| {
        let mut sched = ChokeScheduler::new(seed);
        let out = sched.rechoke_uploads(&peers(base), cfg, 0);
        out.iter().filter(|d| !d.choke && !d.optimistic).count()
    };
    assert_eq!(unchoked(1, 0), 1);
    assert_eq!(unchoked(2, 100), 1);
}

type Booted = (Fixture, common::Built, Engine, tr_engine::EngineHandle);

async fn boot(label: &str, extra: &str) -> TestResult<Booted> {
    let fx = Fixture::new(label)?;
    let files = [
        ("solo/a.bin", pattern(40_000, 1)),
        ("solo/b.bin", pattern(40_000, 2)),
    ];
    let built = build("solo", &files, 16_384)?;
    built.store(&fx)?;
    built.write_payload(&fx, "")?;
    let engine = Engine::start(
        fx.config(extra)?,
        EngineSeams::default(),
        acquire_config_lock(&fx.config)?,
    )
    .await?;
    let handle = engine.handle();
    handle.load_torrents(true).await?;
    Ok((fx, built, engine, handle))
}

fn args(text: &str) -> TestResult<Value> {
    Ok(parse(text.as_bytes())?)
}
#[tokio::test(flavor = "current_thread")]
async fn rename_path_collision_fails_and_keeps_resume() -> TestResult {
    let (fx, built, _engine, h) = boot("rename", "").await?;
    h.save_state().await?;
    let before = fs::read(built.resume_path(&fx)).ok();
    let call = r#"{"ids":[1],"path":"solo/a.bin","name":"b.bin"}"#;
    assert!(h.torrent_rename_path(args(call)?).await.is_err());
    assert!(fx.download.join("solo/a.bin").exists() && fx.download.join("solo/b.bin").exists());
    h.save_state().await?;
    assert_eq!(fs::read(built.resume_path(&fx)).ok(), before);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn remove_with_data_prunes_empty_dirs() -> TestResult {
    let (fx, _built, _engine, h) = boot("remove", "").await?;
    h.torrent_remove(args(r#"{"ids":[1],"delete_local_data":true}"#)?)
        .await?;
    assert!(!fx.download.join("solo").exists());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn torrent_set_rejects_non_string_labels_and_reads_ratio_limit() -> TestResult {
    let (_fx, _built, _engine, h) = boot("set", r#""ratio_limit":3.5"#).await?;
    assert!(
        h.torrent_set(args(r#"{"ids":[1],"labels":[1]}"#)?)
            .await
            .is_err()
    );
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: vec!["seed_ratio_limit".into()],
        format: TorrentGetFormat::Object,
    };
    let rows = h.torrent_get(req).await?.torrents;
    let limit = rows
        .as_array()
        .and_then(|r| r.first())
        .and_then(|r| r.get("seed_ratio_limit"));
    assert_eq!(limit.and_then(Value::as_f64), Some(3.5));
    Ok(())
}

#[test]
fn read_only_open_never_truncates() -> TestResult {
    let fx = Fixture::new("ro")?;
    let path = fx.download.join("keep.bin");
    fs::write(&path, b"payload")?;
    drop(fs::OpenOptions::new().read(true).open(&path)?);
    assert_eq!(fs::read(&path)?, b"payload");
    Ok(())
}
