use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::net::{TcpListener, TcpStream};
use tokio::time::Instant;
use tr_codec::json::{Value, parse};
use tr_codec::{InfoHash, PeerId};

use crate::discovery::{DiscoveryPolicy, DiscoveryToggles};
use crate::disk::lock::acquire_config_lock;
use crate::error::EngineError;
use crate::net::bind::{BindAddresses, SocketOptions};
use crate::net::udp_mux::UdpTx;
use crate::net::{FamilyPolicy, IpFamily};
use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
use crate::peer::utp::{Mux, UTP_MAX_TICK, UTP_MIN_TICK};
use crate::peer::wire::PEER_IO_COMMAND_CAPACITY;
use crate::peer::{PeerAddr, PeerDirection, TransportKind};
use crate::seams::{
    ClockMode, EngineSeams, EnvMode, ManualClock, PrivacyProfile, RngMode, StorageRoots,
};
use crate::session::init::StartupState;
use crate::session::listeners::{
    HANDSHAKE_TIMEOUT, PENDING_HANDSHAKE_CAPACITY, PendingHandshakes, TcpPeerListeners,
};
use crate::session::mediators::DiscoveryMediator;
use crate::session::on_peer::{PeerBook, PeerControl};
use crate::session::{Engine, EngineConfig, settings, timers::{MAINTENANCE_INTERVAL, SessionTimers}};
use crate::torrent::{Torrent, TorrentId, TorrentState, state::TorrentEntry};

#[path = "session_lifecycle_tests.rs"]
mod lifecycle;

type TestResult = Result<(), Box<dyn std::error::Error>>;
const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;
const STRICT: PrivacyProfile = PrivacyProfile::VpnStrict;

struct Fixture {
    root: PathBuf,
    config: PathBuf,
    download: PathBuf,
}

impl Fixture {
    fn new(label: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let name = format!("tr-session-{label}-{}-{stamp}", std::process::id());
        let root = std::env::temp_dir().canonicalize()?.join(name);
        let (config, download) = (root.join("config"), root.join("download"));
        fs::create_dir_all(&config)?;
        fs::create_dir(&download)?;
        Ok(Self {
            root,
            config,
            download,
        })
    }

    fn config(
        &self,
        profile: PrivacyProfile,
        raw_settings: Value,
    ) -> Result<EngineConfig, EngineError> {
        let env = EnvMode::Fixed(Default::default());
        let roots =
            StorageRoots::new(&self.download, None, None, &env)?.with_config_dir(&self.config)?;
        Ok(EngineConfig {
            raw_settings,
            config_dir: self.config.clone(),
            profile,
            roots,
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: false,
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        })
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[tokio::test]
async fn corrupt_settings_fail_closed_even_with_valid_backup() -> TestResult {
    let fixture = Fixture::new("corrupt")?;
    let path = fixture.config.join("settings.json");
    let backup = fixture.config.join("settings.json.bak");
    fs::write(&path, b"{broken")?;
    fs::write(&backup, b"{}")?;
    let lock = acquire_config_lock(&fixture.config)?;
    let config = fixture.config(COMPAT, parse(b"{}")?)?;
    let err = Engine::start(config, EngineSeams::default(), lock).await;
    assert!(matches!(err, Err(EngineError::ConfigCorrupt)));
    assert_eq!(fs::read(&path)?, b"{broken");
    assert_eq!(fs::read(&backup)?, b"{}");
    Ok(())
}

#[test]
fn cookie_state_is_loaded_only_in_upstream_compat() -> TestResult {
    let fixture = Fixture::new("cookies")?;
    fs::write(
        fixture.config.join("cookies.txt"),
        b"example.test\tFALSE\t/announce\tTRUE\t0\tname\tvalue\n",
    )?;
    let seams = EngineSeams::default();
    for (profile, cookies) in [(COMPAT, 1), (STRICT, 0)] {
        let cfg = fixture.config(profile, parse(b"{}")?)?;
        let state = StartupState::load(&cfg, &seams)?;
        assert_eq!(state.cookies.len(), cookies);
    }
    Ok(())
}

#[test]
fn settings_reject_mixed_batches_and_save_both_wire_styles() -> TestResult {
    let fixture = Fixture::new("settings")?;
    let raw = parse(br#"{"peer_port":51413,"rpc_password":"secret","encryption":"allowed"}"#)?;
    let mut config = fixture.config(STRICT, raw.clone())?;
    let clock = ClockMode::Manual(ManualClock::new(0));
    let mut state = StartupState::load(&config, &EngineSeams::default())?;
    let locked = parse(br#"{"peer_port":51414,"dht_enabled":false}"#)?;
    let res = settings::prepare(&config, &locked);
    assert!(matches!(res, Err(EngineError::PrivacyBlocked(_))));
    let outside = parse(br#"{"peer_port":51414,"download_dir":"/config"}"#)?;
    let res = settings::prepare(&config, &outside);
    assert!(matches!(res, Err(EngineError::PathEscape(_))));
    assert_eq!(config.raw_settings, raw);
    let valid_raw = parse(br#"{"peer_port":51414,"encryption":"allowed"}"#)?;
    let valid = settings::prepare(&config, &valid_raw)?;
    assert!(valid.rebind);
    settings::apply(&mut config, &mut state, valid, &clock);
    let lock = acquire_config_lock(&fixture.config)?;
    let file = fixture.config.join("settings.json");
    settings::save(&config, &lock, &EnvMode::Fixed(Default::default()))?;
    let tr4 = parse(&fs::read(&file)?)?;
    assert_eq!(tr4.get("peer-port").and_then(Value::as_u64), Some(51414));
    assert_eq!(tr4.get("encryption").and_then(Value::as_i64), Some(0));
    let modern = EnvMode::Fixed([("TR_SAVE_VERSION_FORMAT".into(), "5".into())].into());
    settings::save(&config, &lock, &modern)?;
    let tr5 = parse(&fs::read(&file)?)?;
    let field = |k: &str| tr5.get(k).and_then(Value::as_str);
    assert_eq!(tr5.get("peer_port").and_then(Value::as_u64), Some(51414));
    assert!(field("encryption") == Some("allowed") && field("rpc_password") == Some("secret"));
    Ok(())
}

#[test]
fn timers_coalesce_during_delays_and_redraw_utp_jitter() -> TestResult {
    let (clock, start) = (ManualClock::new(0), Instant::now());
    let (tx, _rx) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(17));
    let mut timers = SessionTimers::new(start, &mut mux)?;
    assert_eq!(timers.deadline() - start, MAINTENANCE_INTERVAL);
    for (delta, due) in [
        (499, [false, false, false, false]),
        (1, [true, false, false, false]),
        (9_500, [true, true, false, false]),
        (50_000, [true, true, true, false]),
        (300_000, [true, true, true, true]),
    ] {
        clock.advance(Duration::from_millis(delta));
        let now = start + Duration::from_millis(u64::try_from(clock.now_millis())?);
        let pulse = timers.advance(now, &mut mux)?;
        assert_eq!([pulse.maintenance, pulse.rechoke, pulse.peer_info, pulse.save], due);
        assert!(timers.deadline() - now <= MAINTENANCE_INTERVAL);
        let again = timers.advance(now, &mut mux)?;
        assert!(!again.maintenance && !again.rechoke && !again.peer_info && !again.save);
    }
    mux.set_enabled(true);
    let ms = u64::try_from(clock.now_millis())?;
    mux.connect("127.0.0.1:9999".parse()?, ms)?;
    let (t0, t1) = (start + Duration::from_millis(ms), start + Duration::from_millis(ms) + UTP_MAX_TICK);
    timers.sync_utp(t0, &mut mux)?;
    assert!((UTP_MIN_TICK..=UTP_MAX_TICK).contains(&(timers.deadline() - t0)));
    timers.advance(t1, &mut mux)?;
    assert!((UTP_MIN_TICK..=UTP_MAX_TICK).contains(&(timers.deadline() - t1)));
    timers.advance(t1 + Duration::from_secs(31), &mut mux)?;
    assert!(mux.connection_count() == 0 && timers.deadline() - (t1 + Duration::from_secs(31)) > UTP_MAX_TICK);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn pending_handshake_limit_and_timeout_recover_capacity() -> TestResult {
    let start = Instant::now();
    let mut pending = PendingHandshakes::<()>::default();
    let expires = start + HANDSHAKE_TIMEOUT;
    for i in 0..PENDING_HANDSHAKE_CAPACITY {
        let ip = std::net::Ipv4Addr::new(10, 0, 0, u8::try_from(i)?).into();
        assert!(pending.try_start_peer(ip, i % 2 == 0, expires, std::future::pending())?);
    }
    assert!(pending.is_full_for(true) && pending.is_full_for(false));
    let extra = std::net::Ipv4Addr::new(10, 0, 1, 1).into();
    assert!(!pending.try_start_peer(extra, true, expires, std::future::ready(Ok(())))?);
    let result = pending.join_next().await.ok_or("missing handshake")??;
    assert!(matches!(result, Err(EngineError::Io(e)) if e.kind() == ErrorKind::TimedOut));
    let window = HANDSHAKE_TIMEOUT..=HANDSHAKE_TIMEOUT + Duration::from_millis(1);
    assert!(window.contains(&start.elapsed()));
    let later = Instant::now() + HANDSHAKE_TIMEOUT;
    assert!(pending.try_start_peer(extra, true, later, std::future::ready(Ok(())))?);
    pending.shutdown().await;
    assert!(!pending.is_full_for(true) && !pending.is_full_for(false));
    Ok(())
}

#[tokio::test]
async fn strict_mediator_blocks_blocklist_download_and_global_ip() -> TestResult {
    let binds = BindAddresses::parse("", "", STRICT)?;
    let mut mediator = DiscoveryMediator {
        policy: DiscoveryPolicy::new(STRICT, binds, DiscoveryToggles::defaults_for(STRICT)),
        dht: None,
        lpd: None,
        portmap: None,
        announcer: Default::default(),
        udp_tracker: Default::default(),
        ip_cache: crate::net::ip_cache::IpCache::new(STRICT, binds),
    };
    let blocked = mediator.blocklist_download_url("https://example.test/bl");
    assert!(matches!(blocked, Err(EngineError::PrivacyBlocked(_))));
    let env = EnvMode::Fixed(Default::default());
    let ssrf = crate::net::ssrf::SsrfPolicy::new(STRICT, None, false, 9091, &env)?;
    let client = crate::net::http_client::HttpClient {
        tls: None,
        proxy: None,
        policy: &ssrf,
        bind: None,
        ipv6_enabled: false,
        timeout: Duration::from_secs(1),
    };
    let mut pool = crate::spawner::DnsProcPool::new(1);
    let ip = mediator.fetch_global_ip(IpFamily::V4, 0, &client, &mut pool);
    assert!(matches!(ip.await, Err(EngineError::PrivacyBlocked(_))));
    Ok(())
}

#[tokio::test]
async fn tcp_listeners_fail_closed_on_occupied_port() -> TestResult {
    let binds = BindAddresses::parse("127.0.0.1", "", STRICT)?;
    let first = TcpPeerListeners::bind(binds, 0, SocketOptions::default())?;
    let addr = first.local_addr(IpFamily::V4)?.ok_or("missing v4 addr")?;
    assert!(TcpPeerListeners::bind(binds, addr.port(), SocketOptions::default()).is_err());
    Ok(())
}

#[tokio::test]
async fn slow_peer_saturating_mailbox_is_disconnected_without_awaiting() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let remote = listener.local_addr()?;
    let (stream, _accepted) = tokio::try_join!(TcpStream::connect(remote), listener.accept())?;
    let peer = PeerAddr::new(remote)?;
    let tp = crate::peer::io::PeerTransport::tcp(stream, peer, FamilyPolicy::V4Only)?;
    let (tid, hash, pid) = (TorrentId(1), InfoHash([1; 20]), PeerId([2; 20]));
    let mut entry = TorrentEntry::new(Torrent::from_magnet(tid, hash), String::new(), None, 0);
    entry.torrent.state = TorrentState::Running;
    let ht = HandshakeTorrent {
        torrent: tid,
        info_hash: hash,
        peer_id: pid,
        private: false,
    };
    let hs = HandshakeOutcome {
        torrent: ht,
        peer,
        peer_id: PeerId([3; 20]),
        flags: Default::default(),
        transport: TransportKind::Tcp,
        direction: PeerDirection::Outbound,
        crypto: HandshakeCrypto::Plaintext,
        buffered: Default::default(),
    };
    let mut mgr = crate::peer::mgr::PeerManager::new(200, FamilyPolicy::V4Only);
    let (mut bw, mut pool) = (Default::default(), crate::disk::cache::BlockPool::new());
    let mut ctrl = PeerControl {
        manager: &mut mgr,
        bandwidth: &mut bw,
        pool: &mut pool,
    };
    let mut tasks = crate::spawner::ReactorTasks::default();
    let (tx, _rx) = crate::peer::peer_io_event_channel();
    let (mut book, bl, opts) = (PeerBook::default(), Default::default(), Default::default());
    let id = book.attach(&mut ctrl, &entry, hs, tp, &bl, (&mut tasks, tx))?;
    let ka = || tr_codec::wire::bt_msg::BtMsg::KeepAlive;
    for _ in 0..PEER_IO_COMMAND_CAPACITY {
        assert!(book.queue(&mut ctrl, id, ka(), opts, 0)?);
    }
    assert!(!book.queue(&mut ctrl, id, ka(), opts, 0)?);
    assert!(book.get(id).is_some());
    assert!(!book.queue(&mut ctrl, id, ka(), opts, 30_000)?);
    assert!(book.get(id).is_none() && ctrl.manager.disconnect(id).is_none());
    tasks.shutdown().await;
    Ok(())
}
