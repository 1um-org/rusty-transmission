//! Routing table bucket splitting, persistence, and KRPC protocol unit tests.

use std::io;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::PathBuf;
use std::time::Duration;

use tokio::sync::mpsc;
use tr_codec::bencode::{self, BencValue, MAX_DEPTH_TRACKER};
use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcNode, KrpcQuery, KrpcReply, KrpcWant};
use tr_codec::{InfoHash, Port};

use super::dht::{DhtConfig, DhtHandle};
use super::dht_krpc::Krpc;
use super::dht_peers::RateLimit;
use super::dht_persist::{ID_TTL, Identity, MAX_NODES, compact_addr};
use super::dht_table::{Routing, Table};
use super::{DiscoveryPolicy, DiscoveryToggles};
use crate::disk::ConfinedDir;
use crate::net::IpFamily;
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
    let mut id = [0; 20];
    let [first, second, ..] = &mut id;
    (*first, *second) = (high, low);
    id
}

#[test]
fn table_splits_local_bucket_and_counts_verified_family_nodes() {
    let mut table = Table::new(id(u16::MAX), 600);
    for n in 1..=128 {
        table.heard(id(n), v4(1024 + n), NOW, true);
    }
    table.heard(id(0x8000), v4(2000), NOW, true);
    assert_eq!(table.capacities(), [128, 64]);
    for n in 0x8001..0x8040 {
        table.heard(id(n), v4(n), NOW, true);
    }
    table.heard(id(0xc000), v4(3000), NOW, true);
    assert_eq!(table.capacities(), [128, 64, 32]);
    assert!(table.ready(NOW + 900));
    assert!(!table.ready(NOW + 901));
    for n in 1..40 {
        table.heard(id(n), v4(1024 + n), NOW + 901, false);
    }
    assert!(!table.ready(NOW + 901));
    table.heard(id(40), v4(1064), NOW + 901, false);
    assert!(table.ready(NOW + 901));
    assert!(!table.ready(NOW + 7201));
}

#[test]
fn rate_bucket_refills_only_after_exhaustion() {
    let mut limit = RateLimit::new(NOW);
    assert_eq!((0..405).filter(|_| limit.take(NOW)).count(), 400);
    assert_eq!((0..101).filter(|_| limit.take(NOW + 1)).count(), 100);
    assert!(!limit.take(NOW - 1));
    assert_eq!((0..401).filter(|_| limit.take(NOW + 11)).count(), 400);
}

#[test]
fn persistence_enforces_readiness_family_caps_and_identity_ttl() -> TestResult {
    let identity = Identity {
        id: id(500),
        timestamp: NOW,
    };
    let mut routing = Routing::new(identity.id, 1024);
    for n in 1..40 {
        routing.heard(id(n), v4(1000 + n), NOW, true);
        routing.heard(id(n), v6(1000 + n), NOW, true);
    }
    assert!(identity.snapshot(&routing, NOW).is_none());
    routing.heard(id(40), v6(1040), NOW, true);
    for _ in 0..3 {
        routing.missed(v6(1040));
    }
    assert!(identity.snapshot(&routing, NOW).is_none());
    routing.heard(id(40), v6(1040), NOW, true);
    let bytes = identity
        .snapshot(&routing, NOW)
        .ok_or("IPv6 readiness alone permits save")?;
    let state = bencode::decode(&bytes, MAX_DEPTH_TRACKER)?;
    assert_eq!(Identity::restore(Some(&state), id(501), NOW).1.len(), 79);
    for n in 1..=350 {
        let node_id = id(n * 181);
        routing.heard(node_id, v4(1000 + n), NOW, true);
        routing.heard(node_id, v6(1000 + n), NOW, true);
    }
    let bytes = identity.snapshot(&routing, NOW).ok_or("ready table")?;
    let state = bencode::decode(&bytes, MAX_DEPTH_TRACKER)?;
    assert_eq!(
        state
            .get(b"nodes")
            .and_then(BencValue::as_bytes)
            .map(<[u8]>::len),
        Some(MAX_NODES * 6)
    );
    assert_eq!(
        state
            .get(b"nodes6")
            .and_then(BencValue::as_bytes)
            .map(<[u8]>::len),
        Some(MAX_NODES * 18)
    );
    let (saved, addrs) = Identity::restore(Some(&state), id(501), NOW + ID_TTL - 1);
    assert_eq!(saved.id, identity.id);
    assert_eq!(saved.timestamp, NOW);
    assert_eq!(addrs.len(), MAX_NODES * 2);
    let (fresh, addrs) = Identity::restore(Some(&state), id(501), NOW + ID_TTL);
    assert_eq!(fresh.id, id(501));
    assert_eq!(addrs.len(), MAX_NODES * 2);
    Ok(())
}

fn packet(
    rx: &mut mpsc::Receiver<UdpOutPacket>,
) -> Result<(SocketAddr, KrpcMessage), Box<dyn std::error::Error>> {
    let packet = rx.try_recv()?;
    Ok((packet.destination, KrpcMessage::decode(&packet.payload)?))
}

#[test]
fn krpc_correlates_lookup_reply_and_drops_v6_referrals_and_values() -> TestResult {
    let (udp, mut udp_rx) = UdpTx::channel();
    let (peers, mut peer_rx) = mpsc::channel(2);
    let mut krpc = Krpc::new(
        id(1),
        udp,
        peers,
        KrpcWant {
            v4: true,
            v6: false,
        },
        [8; 32],
        NOW,
    );
    let mut routing = Routing::new(id(1), 128);
    let addr = v4(6001);
    let hash = InfoHash::from_bytes(id(6));
    let port = Port::new(51413)?;
    routing.heard(id(2), addr, NOW, true);
    krpc.start_lookup(hash, port, &routing, NOW);
    let (dest, query) = packet(&mut udp_rx)?;
    assert_eq!(dest, addr);
    assert!(
        matches!(query.body, KrpcBody::Query(KrpcQuery::GetPeers { info_hash, .. }) if info_hash == hash)
    );
    let reply = KrpcMessage {
        tid: query.tid,
        body: KrpcBody::Reply(KrpcReply {
            id: id(2),
            token: Some(vec![32]),
            values: vec![
                compact_addr(v4(1)),
                compact_addr(v4(7000)),
                compact_addr(v6(8000)),
            ],
            nodes6: vec![KrpcNode {
                id: id(3),
                addr: compact_addr(v6(6001)),
            }],
            ..KrpcReply::default()
        }),
    };
    krpc.packet(v4(6002), reply.clone(), &mut routing, NOW);
    assert!(peer_rx.try_recv().is_err());
    krpc.packet(addr, reply, &mut routing, NOW);
    let event = peer_rx.try_recv()?;
    assert_eq!(event.info_hash, hash);
    assert_eq!(event.peers, [v4(7000)]);
    let (dest, sent) = packet(&mut udp_rx)?;
    assert_eq!(dest, addr);
    assert!(
        matches!(sent.body, KrpcBody::Query(KrpcQuery::AnnouncePeer { token, .. }) if token == [32])
    );
    assert!(udp_rx.try_recv().is_err());
    assert!(!routing.table(IpFamily::V6).ready(NOW));
    Ok(())
}

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> io::Result<Self> {
        let path = crate::seams::temp_root::unique_temp_root("tr-dht");
        std::fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(self.0.join("dht.dat"));
        let _ = std::fs::remove_dir(&self.0);
    }
}

#[tokio::test(flavor = "current_thread")]
async fn actor_filters_private_calls_and_persists_forty_verified_nodes() -> TestResult {
    let directory = TestDir::new()?;
    let profile = PrivacyProfile::UpstreamCompat;
    let binds = BindAddresses::parse("127.0.0.1", "", profile)?;
    let policy = DiscoveryPolicy::new(profile, binds, DiscoveryToggles::default());
    let dir = ConfinedDir::open_root(&directory.0, profile)?;
    let port = Port::new(51413)?;
    let cfg = DhtConfig {
        bootstrap_file: PathBuf::new(),
        bootstrap_host: String::new(),
        max_nodes: MAX_NODES,
        state_dir: dir.try_clone()?,
        v4_enabled: true,
        v6_enabled: false,
    };
    let (udp, mut sent) = UdpTx::channel();
    let (peers, _events) = mpsc::channel(2);
    let seams = EngineSeams {
        clock: ClockMode::Manual(ManualClock::new(NOW * 1000)),
        rng: RngMode::Seeded(8),
        ..EngineSeams::default()
    };
    let mut tasks = ReactorTasks::default();
    let handle = DhtHandle::start(
        cfg,
        &seams,
        policy,
        udp,
        peers,
        &mut tasks,
        &mut DnsProcPool::new(2),
    )?;
    handle.add_peer_node(v4(6999), true);
    handle.add_node(v6(7000));
    for n in 1..=40 {
        handle.add_node(v4(7000 + n));
    }
    for n in 1..=40 {
        let pkt = tokio::time::timeout(Duration::from_secs(2), sent.recv())
            .await?
            .ok_or("probe")?;
        assert_eq!(pkt.destination, v4(7000 + n));
        let probe = KrpcMessage::decode(&pkt.payload)?;
        assert!(matches!(probe.body, KrpcBody::Query(KrpcQuery::Ping(_))));
        let body = KrpcBody::Reply(KrpcReply {
            id: id(n),
            ..KrpcReply::default()
        });
        handle.handle_packet(
            pkt.destination,
            &KrpcMessage {
                tid: probe.tid,
                body,
            }
            .encode()?,
        );
    }
    handle.announce_torrent(InfoHash::from_bytes(id(555)), port, true);
    assert!(handle.shutdown_save(&dir, true).await?);
    let mut discoveries = 0;
    while let Ok((_, msg)) = packet(&mut sent) {
        assert!(matches!(
            msg.body,
            KrpcBody::Query(KrpcQuery::FindNode { .. })
        ));
        discoveries += 1;
    }
    assert_eq!(discoveries, 40);
    let bytes = std::fs::read(directory.0.join("dht.dat"))?;
    let state = bencode::decode(&bytes, MAX_DEPTH_TRACKER)?;
    assert_eq!(Identity::restore(Some(&state), id(999), NOW).1.len(), 40);
    assert!(state.get(b"nodes6").is_none());
    tasks.join_next().await.ok_or("DHT actor join")??;
    Ok(())
}

#[test]
fn inbound_and_outbound_counters_split_cleanly() -> TestResult {
    let (udp, mut udp_rx) = UdpTx::channel();
    let (peers, _peer_rx) = mpsc::channel(2);
    let mut krpc = Krpc::new(
        id(1),
        udp,
        peers,
        KrpcWant {
            v4: true,
            v6: false,
        },
        [8; 32],
        NOW,
    );
    let mut routing = Routing::new(id(1), 128);

    // 400 inbound queries fit in RateLimit burst; the 401st and 402nd drop.
    for n in 0..402u16 {
        let msg = KrpcMessage {
            tid: n.to_be_bytes().to_vec(),
            body: KrpcBody::Query(KrpcQuery::Ping(id(2))),
        };
        krpc.packet(v4(5000 + (n % 50)), msg, &mut routing, NOW);
    }
    while udp_rx.try_recv().is_ok() {}

    // 2 outbound probes, 1 timed out.
    krpc.probe(v4(6001), NOW);
    krpc.probe(v4(6002), NOW);
    let pkt1 = udp_rx.try_recv()?;
    let msg1 = KrpcMessage::decode(&pkt1.payload)?;
    krpc.packet(
        pkt1.destination,
        KrpcMessage {
            tid: msg1.tid,
            body: KrpcBody::Reply(KrpcReply {
                id: id(3),
                ..Default::default()
            }),
        },
        &mut routing,
        NOW,
    );
    krpc.tick(NOW + 60, &mut routing);

    let snap = krpc.snapshot(&routing);
    let detail = krpc.detail_snapshot(true);
    assert_eq!(snap.rate_limit_drops, 2);
    // 2 initial probes + 1 follow-up FindNode triggered by v4(6001) probe reply.
    assert_eq!(snap.queries_sent, 3);
    assert_eq!(snap.queries_ok, 1);
    assert_eq!(snap.queries_timeout, 2);
    assert_eq!(detail.inbound_queries, 402);
    assert_eq!(detail.inbound_rate_limit_drops, 2);
    assert_eq!(detail.outbound_queries, 3);
    assert_eq!(detail.outbound_timeouts, 2);
    assert_eq!(detail.outbound_rate_limit_drops, 0);
    Ok(())
}
