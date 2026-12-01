#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::net::UdpSocket;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tr_codec::bencode::{self, BencValue, MAX_DEPTH_TRACKER};
use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcNode, KrpcQuery, KrpcReply};
use tr_codec::{CompactAddr, Port, SocketAddr4};
use tr_engine::discovery::dht::{DhtConfig, DhtHandle};
use tr_engine::discovery::{DiscoveryPolicy, DiscoveryToggles};
use tr_engine::disk::ConfinedDir;
use tr_engine::net::IpFamily;
use tr_engine::net::bind::{BindAddresses, SocketOptions};
use tr_engine::net::udp_mux::{DualUdpSockets, UdpMux};
use tr_engine::seams::{ClockMode, EngineSeams, ManualClock, PrivacyProfile, RngMode, UdpMode};
use tr_engine::spawner::{DnsProcPool, ReactorTasks};

#[path = "dht_local/privacy_tests.rs"]
mod privacy_tests;

type TestResult = Result<(), Box<dyn Error>>;
const STRICT: PrivacyProfile = PrivacyProfile::VpnStrict;
const NODES: u8 = 40;

struct StateDirectory(PathBuf);

impl StateDirectory {
    fn new() -> Result<Self, Box<dyn Error>> {
        let base = std::env::temp_dir().canonicalize()?;
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let pid = std::process::id();
        for attempt in 0..1024u32 {
            let dir = base.join(format!("tr-dht-{pid}-{stamp}-{attempt}"));
            match fs::create_dir(&dir) {
                Ok(()) => return Ok(Self(dir)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.into()),
            }
        }
        Err(io::Error::new(io::ErrorKind::AlreadyExists, "exhausted temp dir attempts").into())
    }
}

impl Drop for StateDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct ReceiveDht(mpsc::Sender<(SocketAddr, Vec<u8>)>);

impl UdpMux for ReceiveDht {
    fn dht_packet(&mut self, source: SocketAddr, packet: &[u8]) {
        let _ = self.0.try_send((source, packet.to_vec()));
    }
    fn tracker_packet(&mut self, _: SocketAddr, _: &[u8]) {}
    fn utp_packet(&mut self, _: SocketAddr, _: &[u8]) -> bool {
        false
    }
    fn issue_deferred_acks(&mut self) {}
}

fn policy(addr: BindAddresses) -> DiscoveryPolicy {
    DiscoveryPolicy::new(
        STRICT,
        addr,
        DiscoveryToggles {
            dht: true,
            ..DiscoveryToggles::defaults_for(STRICT)
        },
    )
}

fn seams() -> EngineSeams {
    EngineSeams {
        clock: ClockMode::Manual(ManualClock::new(1_700_000_000_000)),
        rng: RngMode::Seeded(1),
        ..EngineSeams::default()
    }
}

fn config(
    path: &Path,
    port: Port,
    bootstrap_file: &str,
) -> Result<DhtConfig, tr_engine::EngineError> {
    Ok(DhtConfig {
        port,
        state_dir: ConfinedDir::open_root(path, STRICT)?,
        bootstrap_file: bootstrap_file.into(),
        bootstrap_host: String::new(),
        max_nodes: 300,
        v4_enabled: true,
        v6_enabled: true,
    })
}

async fn responder(
    socket: UdpSocket,
    id: [u8; 20],
    contacts: Vec<KrpcNode>,
) -> Result<(), tr_engine::EngineError> {
    let mut buffer = [0; 4096];
    loop {
        let (len, source) = socket.recv_from(&mut buffer).await?;
        let bytes = buffer
            .get(..len)
            .ok_or_else(|| io::Error::other("invalid datagram length"))?;
        let message = KrpcMessage::decode(bytes)?;
        let KrpcBody::Query(query) = message.body else {
            continue;
        };
        let nodes = if matches!(query, KrpcQuery::FindNode { .. }) {
            contacts.clone()
        } else {
            Vec::new()
        };
        let reply = KrpcMessage {
            tid: message.tid,
            body: KrpcBody::Reply(KrpcReply {
                id,
                nodes,
                ..KrpcReply::default()
            }),
        };
        socket.send_to(&reply.encode()?, source).await?;
    }
}

#[tokio::test(flavor = "current_thread")]
async fn bootstraps_forty_loopback_nodes_and_saves_the_confirmed_routes() -> TestResult {
    let temp = StateDirectory::new()?;
    let binds = BindAddresses::parse("127.0.0.1", "", STRICT)?;
    let socket = DualUdpSockets::bind(binds, 0, SocketOptions::default(), UdpMode::Kernel)?;
    let addr = socket
        .local_addr(IpFamily::V4)?
        .ok_or_else(|| io::Error::other("expected a DHT bind"))?;
    let port = Port::new(addr.port())?;

    let seed = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    fs::write(
        temp.0.join("bootstrap"),
        format!("127.0.0.1 {}\n", seed.local_addr()?.port()),
    )?;
    let mut mock_tasks = ReactorTasks::default();
    const REFERRALS: usize = 13;
    let mut contacts = Vec::new();
    let mut sockets = Vec::new();
    let mut expected = BTreeSet::from([seed.local_addr()?.port()]);
    for index in 2..=NODES {
        let peer = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let port = peer.local_addr()?.port();
        expected.insert(port);
        contacts.push(KrpcNode {
            id: [index; 20],
            addr: v4(port),
        });
        sockets.push((peer, [index; 20]));
    }
    // Each referral page stays within the codec limit for a single KRPC reply.
    for (index, (socket, id)) in sockets.into_iter().enumerate() {
        let next_page = contacts
            .chunks(REFERRALS)
            .nth(index / REFERRALS + 1)
            .filter(|_| index.is_multiple_of(REFERRALS))
            .unwrap_or_default();
        mock_tasks.spawn(responder(socket, id, next_page.to_vec()))?;
    }
    let first_page = contacts
        .get(..REFERRALS)
        .ok_or_else(|| io::Error::other("missing bootstrap referrals"))?;
    mock_tasks.spawn(responder(seed, [1; 20], first_page.to_vec()))?;

    let mut socket_tasks = ReactorTasks::default();
    let (inbound, mut packets) = mpsc::channel(256);
    let udp = socket.start(ReceiveDht(inbound), &mut socket_tasks)?;
    let mut dht_tasks = ReactorTasks::default();
    let (peers, _peer_events) = mpsc::channel(8);
    let handle = DhtHandle::start(
        config(&temp.0, port, "bootstrap")?,
        &seams(),
        policy(binds),
        udp,
        peers,
        &mut dht_tasks,
        &mut DnsProcPool::new(2),
    )?;

    timeout(Duration::from_secs(8), async {
        let mut seen = BTreeSet::new();
        while seen.len() < expected.len() {
            tokio::select! {
                message = packets.recv() => {
                    let (source, bytes) = message.ok_or_else(|| io::Error::other("UDP mux stopped"))?;
                    assert!(matches!(KrpcMessage::decode(&bytes)?.body, KrpcBody::Reply(_)));
                    assert!(expected.contains(&source.port()));
                    handle.handle_packet(source, &bytes);
                    seen.insert(source.port());
                }
                result = mock_tasks.join_next() => {
                    return Err(io::Error::other(format!("DHT test responder stopped: {result:?}")).into());
                }
            }
        }
        Ok::<(), Box<dyn Error>>(())
    }).await??;
    let directory = ConfinedDir::open_root(&temp.0, STRICT)?;
    assert!(
        timeout(
            Duration::from_secs(2),
            handle.shutdown_save(&directory, true)
        )
        .await??
    );
    let saved = bencode::decode(&fs::read(temp.0.join("dht.dat"))?, MAX_DEPTH_TRACKER)?;
    let bytes = saved
        .get(b"nodes")
        .and_then(BencValue::as_bytes)
        .ok_or_else(|| io::Error::other("dht.dat lacks IPv4 contacts"))?;
    let saved_ports = CompactAddr::decode_v4(bytes)?
        .into_iter()
        .map(|addr| addr.port)
        .collect();
    assert_eq!(expected, saved_ports);
    assert!(saved.get(b"nodes6").is_none());
    dht_tasks.shutdown().await;
    socket_tasks.shutdown().await;
    mock_tasks.shutdown().await;
    Ok(())
}

fn v4(port: u16) -> CompactAddr {
    CompactAddr::V4(SocketAddr4 {
        ip: Ipv4Addr::LOCALHOST.octets(),
        port,
    })
}
