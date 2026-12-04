#![forbid(unsafe_code)]
//! Timing-hardening regressions: UDP mux survival, uTP SYN/budget handling, rebind cleanup.

use std::error::Error;
use std::net::SocketAddr;
use std::time::Duration;

use tokio::sync::mpsc;
use tr_codec::InfoHash;
use tr_codec::metainfo::AnnounceList;
use tr_engine::discovery::announcer::{AnnounceEvent, Announcer};
use tr_engine::net::bind::{BindAddresses, SocketOptions, bind_udp};
use tr_engine::net::ip_cache::IpCache;
use tr_engine::net::udp_mux::{DualUdpSockets, UdpMux};
use tr_engine::net::{FamilyPolicy, IpFamily};
use tr_engine::peer::utp::{MAX_UTP_CONNECTIONS, UTP_IN_FLIGHT_LIMIT, UtpEvent, UtpMux};
use tr_engine::seams::{PrivacyProfile, UdpMode};
use tr_engine::spawner::ReactorTasks;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

#[path = "hardening_adversarial/utp_pair.rs"]
mod utp_pair;

use utp_pair::{Node, connect, step, transfer};

struct Hooks(mpsc::Sender<(SocketAddr, Vec<u8>)>);

impl UdpMux for Hooks {
    fn dht_packet(&mut self, source: SocketAddr, packet: &[u8]) {
        self.0.try_send((source, packet.to_vec())).ok();
    }
    fn tracker_packet(&mut self, _: SocketAddr, _: &[u8]) {}
    fn utp_packet(&mut self, _: SocketAddr, _: &[u8]) -> bool {
        false
    }
    fn issue_deferred_acks(&mut self) {}
}

async fn next_packet(
    rx: &mut mpsc::Receiver<(SocketAddr, Vec<u8>)>,
) -> TestResult<(SocketAddr, Vec<u8>)> {
    tokio::time::timeout(Duration::from_secs(5), rx.recv())
        .await?
        .ok_or_else(|| "hook channel closed".into())
}

/// P0-6: a failing datagram path (send to a closed port) must not stop RX or TX.
#[tokio::test(flavor = "current_thread")]
async fn udp_mux_keeps_running_after_transient_errors() -> TestResult {
    let socket = bind_udp("127.0.0.1:0".parse()?, SocketOptions::default())?;
    let mux_addr = socket.local_addr()?;
    let dual = DualUdpSockets::new(Some(socket), None, FamilyPolicy::V4Only, UdpMode::Kernel);
    let (hook_tx, mut hook_rx) = mpsc::channel(64);
    let mut tasks = ReactorTasks::default();
    let tx = dual.start(Hooks(hook_tx), &mut tasks)?;
    let dead = tokio::net::UdpSocket::bind("127.0.0.1:0").await?;
    let dead_addr = dead.local_addr()?;
    drop(dead);
    let peer = tokio::net::UdpSocket::bind("127.0.0.1:0").await?;
    for round in 0..8u8 {
        assert!(tx.try_send(dead_addr, b"into-the-void"));
        peer.send_to(&[b'd', round], mux_addr).await?;
        let (source, packet) = next_packet(&mut hook_rx).await?;
        assert_eq!((source, packet), (peer.local_addr()?, vec![b'd', round]));
        assert!(tasks.try_join_next().is_none(), "mux task exited");
    }
    assert!(tx.try_send(peer.local_addr()?, b"alive"));
    let mut buf = [0u8; 16];
    let (len, _) = tokio::time::timeout(Duration::from_secs(5), peer.recv_from(&mut buf)).await??;
    assert_eq!(buf.get(..len), Some(b"alive".as_slice()));
    Ok(())
}

/// P1-19: spoofed SYNs never surface `Connected` and do not block a real inbound uTP peer.
#[test]
fn spoofed_syns_emit_no_connected_and_do_not_block_real_peers() -> TestResult {
    let mut server = Node::new(7, "127.0.0.1:7201")?;
    let mut client = Node::new(8, "127.0.0.1:7202")?;
    for n in 0..100u16 {
        let source: SocketAddr = format!("10.30.{}.{}:9000", n / 50, n % 50 + 1).parse()?;
        let mut other = Node::new(100 + u64::from(n), &source.to_string())?;
        other.mux.connect(server.addr, 1)?;
        other.forward_to(&mut server, 1);
    }
    assert!(server.mux.connection_count() <= MAX_UTP_CONNECTIONS);
    let premature = server
        .mux
        .drain_events()
        .into_iter()
        .filter(|event| matches!(event, UtpEvent::Connected { .. }))
        .count();
    assert_eq!(premature, 0, "SYN alone must not emit Connected");
    // Spoofed half-opens never complete; they expire on the SynReceived deadline.
    server.service(10_000)?;
    assert_eq!(
        server.mux.connection_count(),
        0,
        "spoofed half-opens linger"
    );
    let (out, mut inc) = connect(&mut client, &mut server)?;
    let (_, got) = transfer(
        (&mut client, &mut server),
        (&out, &mut inc),
        64 * 1024,
        20_000,
    )?;
    assert_eq!(got, 64 * 1024);
    Ok(())
}

/// P1-20: 48 streams against the 12 MiB budget stay bounded and the healthy peer keeps flowing.
#[test]
fn forty_eight_streams_respect_budget_without_dropping_healthy_peer() -> TestResult {
    const STREAMS: usize = 48;
    let mut server = Node::new(21, "127.0.0.1:7301")?;
    let mut client = Node::new(22, "127.0.0.1:7302")?;
    let (out, mut inc) = connect(&mut client, &mut server)?;
    let mut idle = Vec::new();
    for _ in 1..STREAMS {
        client.mux.connect(server.addr, 300)?;
    }
    for now in 301..600 {
        step(&mut client, &mut server, now)?;
        idle.extend(client.mux.drain_events());
        if server.mux.connection_count() == STREAMS {
            break;
        }
    }
    assert_eq!(server.mux.connection_count(), STREAMS);
    let streams: Vec<_> = idle
        .into_iter()
        .filter_map(|event| match event {
            UtpEvent::Connected { stream, .. } => Some(stream),
            _ => None,
        })
        .collect();
    let junk = bytes::Bytes::from(vec![0x5A; 16 * 1024]);
    for stream in &streams {
        for _ in 0..16 {
            if stream.try_write(junk.clone()).is_err() {
                break;
            }
        }
    }
    let total = 2 * 1024 * 1024;
    let (_, got) = transfer((&mut client, &mut server), (&out, &mut inc), total, 600)?;
    assert_eq!(got, total, "healthy peer starved");
    assert!(server.mux.buffered() <= UTP_IN_FLIGHT_LIMIT);
    assert_eq!(server.mux.connection_count(), STREAMS);
    Ok(())
}

/// P1-18 / P2 [T9.09]: rebind aborts orphaned UDP txns and drops stale IP lookups.
#[test]
fn rebind_cleanup_reannounces_tiers_and_clears_ip_lookup() -> TestResult {
    let hash = InfoHash::from_bytes([9; 20]);
    let list = AnnounceList::from_tiers(&[vec!["udp://tracker.example:6969/announce".to_owned()]]);
    let mut announcer = Announcer::new(false);
    announcer.register(hash, &list, 0);
    announcer.queue_event(hash, AnnounceEvent::Started, 0);
    assert_eq!(announcer.tick(1).announces.len(), 1);
    assert!(
        announcer.tick(2).announces.is_empty(),
        "txn still in flight"
    );
    assert!(
        !announcer.manual_announce(hash, 3),
        "blocked by orphaned txn"
    );
    announcer.abort_udp_in_flight();
    assert!(announcer.manual_announce(hash, 3), "tier must re-announce");
    assert_eq!(announcer.tick(4).announces.len(), 1);

    let binds = BindAddresses::parse("", "", PrivacyProfile::UpstreamCompat)?;
    let mut old = IpCache::new(PrivacyProfile::UpstreamCompat, binds);
    if old.refresh_source(IpFamily::V4, 0).is_ok() {
        let query = old.begin_query(IpFamily::V4, 0)?.ok_or("no query")?;
        assert!(old.begin_query(IpFamily::V4, 0)?.is_none(), "pending");
        old.abort_pending(query);
        assert!(old.begin_query(IpFamily::V4, 0)?.is_some());
    }
    Ok(())
}
