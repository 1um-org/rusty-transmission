use std::io;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::sync::mpsc;
use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcQuery, KrpcReply};

use super::dht::{DhtConfig, DhtHandle};
use super::dht_persist::MAX_NODES;
use super::{DiscoveryPolicy, DiscoveryToggles};
use crate::disk::ConfinedDir;
use crate::net::bind::BindAddresses;
use crate::net::udp_mux::{UdpOutPacket, UdpTx};
use crate::seams::{ClockMode, EngineSeams, ManualClock, PrivacyProfile, RngMode};
use crate::spawner::{DnsProcPool, ReactorTasks};

type TestResult = Result<(), Box<dyn std::error::Error>>;
const NOW: i64 = 2_800_000;

fn v4(port: u16) -> SocketAddr {
    (Ipv4Addr::LOCALHOST, port).into()
}

fn v6(port: u16) -> SocketAddr {
    (Ipv6Addr::LOCALHOST, port).into()
}

fn id(n: u16) -> [u8; 20] {
    let [high, low] = n.to_be_bytes();
    let mut out = [0; 20];
    let [first, second, ..] = &mut out;
    (*first, *second) = (high, low);
    out
}

struct TestDir(PathBuf);

impl TestDir {
    fn new(tag: &str) -> io::Result<Self> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("tr-dht-{tag}-{}-{nanos}", std::process::id()));
        std::fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(self.0.join("dht.dat"));
        let _ = std::fs::remove_file(self.0.join("dht.bootstrap"));
        let _ = std::fs::remove_dir(&self.0);
    }
}

async fn recv_msg(
    sent: &mut mpsc::Receiver<UdpOutPacket>,
    wait: Duration,
) -> Result<(SocketAddr, KrpcMessage), Box<dyn std::error::Error>> {
    let pkt = tokio::time::timeout(wait, sent.recv())
        .await?
        .ok_or("expected DHT UDP packet")?;
    Ok((pkt.destination, KrpcMessage::decode(&pkt.payload)?))
}

async fn verify_forty_v4_nodes(
    handle: &DhtHandle,
    sent: &mut mpsc::Receiver<UdpOutPacket>,
) -> TestResult {
    for n in 1..=40 {
        handle.add_node(v4(7000 + n));
    }
    for n in 1..=40 {
        let (dest, probe) = recv_msg(sent, Duration::from_secs(2)).await?;
        assert_eq!(dest, v4(7000 + n));
        assert!(matches!(probe.body, KrpcBody::Query(KrpcQuery::Ping(_))));
        let reply = KrpcMessage {
            tid: probe.tid,
            body: KrpcBody::Reply(KrpcReply {
                id: id(n),
                ..KrpcReply::default()
            }),
        };
        handle.handle_packet(dest, &reply.encode()?);
    }
    for _ in 0..40 {
        let (_, msg) = recv_msg(sent, Duration::from_secs(2)).await?;
        assert!(matches!(
            msg.body,
            KrpcBody::Query(KrpcQuery::FindNode { .. })
        ));
    }
    Ok(())
}

struct Harness {
    _tmp: TestDir,
    dir: ConfinedDir,
    clock: ManualClock,
    handle: DhtHandle,
    sent: mpsc::Receiver<UdpOutPacket>,
    tasks: ReactorTasks<()>,
}

fn start_dht(
    tag: &str,
    bootstrap_file: Option<&[u8]>,
    bootstrap_host: &str,
    v6_enabled: bool,
    seed: u64,
    dns: &mut DnsProcPool,
) -> Result<Harness, Box<dyn std::error::Error>> {
    let tmp = TestDir::new(tag)?;
    let mut bfile = PathBuf::new();
    if let Some(bytes) = bootstrap_file {
        std::fs::write(tmp.0.join("dht.bootstrap"), bytes)?;
        bfile = PathBuf::from("dht.bootstrap");
    }
    let profile = PrivacyProfile::UpstreamCompat;
    let binds = BindAddresses::parse("127.0.0.1", if v6_enabled { "::1" } else { "" }, profile)?;
    let policy = DiscoveryPolicy::new(profile, binds, DiscoveryToggles::default());
    let dir = ConfinedDir::open_root(&tmp.0, profile)?;
    let cfg = DhtConfig {
        bootstrap_file: bfile,
        bootstrap_host: bootstrap_host.into(),
        max_nodes: MAX_NODES,
        state_dir: dir.try_clone()?,
        v4_enabled: true,
        v6_enabled,
    };
    let (udp, sent) = UdpTx::channel();
    let (peers, _events) = mpsc::channel(2);
    let clock = ManualClock::new(NOW * 1000);
    let seams = EngineSeams {
        clock: ClockMode::Manual(clock.clone()),
        rng: RngMode::Seeded(seed),
        ..EngineSeams::default()
    };
    let mut tasks = ReactorTasks::default();
    let handle = DhtHandle::start(cfg, &seams, policy, udp, peers, &mut tasks, dns)?;
    Ok(Harness {
        _tmp: tmp,
        dir,
        clock,
        handle,
        sent,
        tasks,
    })
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn maintenance_tick_reseeds_bootstrap_nodes_when_unready() -> TestResult {
    let mut h = start_dht(
        "reseed",
        None,
        "127.0.0.1",
        false,
        11,
        &mut DnsProcPool::new(2),
    )?;
    let (dest, first) = recv_msg(&mut h.sent, Duration::from_secs(2)).await?;
    assert_eq!(dest, v4(6881));
    assert!(matches!(first.body, KrpcBody::Query(KrpcQuery::Ping(_))));
    assert!(h.sent.try_recv().is_err());

    h.clock.advance(Duration::from_secs(60));
    let (retry_dest, retry) = recv_msg(&mut h.sent, Duration::from_secs(65)).await?;
    assert_eq!(retry_dest, v4(6881));
    assert!(matches!(retry.body, KrpcBody::Query(KrpcQuery::Ping(_))));

    assert!(!h.handle.shutdown_save(&h.dir, false).await?);
    h.tasks.join_next().await.ok_or("DHT actor join")??;
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn v4_only_readiness_clears_bootstrap_without_waiting_for_v6() -> TestResult {
    let mut h = start_dht(
        "v4ready",
        Some(b"127.0.0.1 6881\n127.0.0.1 6882\n"),
        "",
        false,
        12,
        &mut DnsProcPool::new(2),
    )?;
    verify_forty_v4_nodes(&h.handle, &mut h.sent).await?;
    tokio::time::advance(Duration::from_secs(5)).await;
    tokio::task::yield_now().await;
    assert!(h.sent.try_recv().is_err());

    assert!(!h.handle.shutdown_save(&h.dir, false).await?);
    h.tasks.join_next().await.ok_or("DHT actor join")??;
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn dual_stack_skips_ready_v4_and_keeps_bootstrapping_unready_v6() -> TestResult {
    let mut h = start_dht(
        "dualready",
        Some(b"127.0.0.1 6881\n::1 6882\n"),
        "",
        true,
        13,
        &mut DnsProcPool::new(2),
    )?;
    verify_forty_v4_nodes(&h.handle, &mut h.sent).await?;
    let (dest, msg) = recv_msg(&mut h.sent, Duration::from_secs(2)).await?;
    assert_eq!(dest, v6(6882));
    assert!(matches!(msg.body, KrpcBody::Query(KrpcQuery::Ping(_))));
    assert!(h.sent.try_recv().is_err());

    h.clock.advance(Duration::from_secs(60));
    let mut retried_v6 = false;
    for _ in 0..8 {
        let (dest, msg) = recv_msg(&mut h.sent, Duration::from_secs(65)).await?;
        if matches!(msg.body, KrpcBody::Query(KrpcQuery::Ping(_))) {
            assert_eq!(dest, v6(6882));
            retried_v6 = true;
            break;
        }
    }
    assert!(retried_v6);

    assert!(!h.handle.shutdown_save(&h.dir, false).await?);
    h.tasks.join_next().await.ok_or("DHT actor join")??;
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn offline_boot_retriggers_bootstrap_dns_on_maintenance_tick() -> TestResult {
    // Fill caller's DNS pool so boot-time lookup fails (simulating offline start).
    let (mut boot_dns, mut gates) = (DnsProcPool::new(1), Vec::new());
    for _ in 0..3 {
        let (tx, rx) = tokio::sync::oneshot::channel::<()>();
        let reply = boot_dns.try_submit(move || {
            let _ = rx.blocking_recv();
        })?;
        gates.push((tx, reply));
    }
    let mut h = start_dht("offline-dns", None, "localhost", false, 14, &mut boot_dns)?;
    drop((gates, boot_dns));
    // Poll the DHT actor once at T=0 so its 60s maintenance interval anchors at T=60s.
    tokio::task::yield_now().await;

    tokio::time::advance(Duration::from_secs(30)).await;
    tokio::task::yield_now().await;
    assert!(h.sent.try_recv().is_err());

    h.clock.advance(Duration::from_secs(60));
    tokio::time::advance(Duration::from_secs(31)).await;
    tokio::task::yield_now().await;
    tokio::time::resume();
    let (dest, msg) = recv_msg(&mut h.sent, Duration::from_secs(5)).await?;
    assert_eq!(dest, v4(6881));
    assert!(matches!(msg.body, KrpcBody::Query(KrpcQuery::Ping(_))));

    assert!(!h.handle.shutdown_save(&h.dir, false).await?);
    h.tasks.join_next().await.ok_or("DHT actor join")??;
    Ok(())
}
