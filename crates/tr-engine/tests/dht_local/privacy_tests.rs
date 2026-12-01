#![forbid(unsafe_code)]

use super::{STRICT, StateDirectory, TestResult, config, policy, seams, v4};
use std::io;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcNode, KrpcQuery, KrpcReply};
use tr_codec::{CompactAddr, InfoHash, Port, SocketAddr6};
use tr_engine::discovery::dht::DhtHandle;
use tr_engine::disk::ConfinedDir;
use tr_engine::net::FamilyPolicy;
use tr_engine::net::bind::BindAddresses;
use tr_engine::net::udp_mux::UdpTx;
use tr_engine::spawner::{DnsProcPool, ReactorTasks};

#[tokio::test(flavor = "current_thread")]
async fn strict_dht_drops_ipv6_contacts_and_private_torrent_requests() -> TestResult {
    let temp = StateDirectory::new()?;
    let mut tasks = ReactorTasks::default();
    let (udp, mut packets) = UdpTx::channel();
    let (peers, mut peer_events) = mpsc::channel(8);
    let binds = BindAddresses::parse("127.0.0.1", "", STRICT)?;
    assert_eq!(binds.family_policy(), FamilyPolicy::V4Only);
    let port = Port::new(12000)?;
    let handle = DhtHandle::start(
        config(&temp.0, port, "")?,
        &seams(),
        policy(binds),
        udp,
        peers,
        &mut tasks,
        &mut DnsProcPool::new(2),
    )?;
    let node: SocketAddr = "127.0.0.1:12001".parse()?;
    let public_candidate: SocketAddr = "127.0.0.1:12002".parse()?;
    let private_candidate: SocketAddr = "127.0.0.1:12003".parse()?;

    handle.add_peer_node(private_candidate, true);
    handle.add_node(node);
    let (destination, ping) = next_query(&mut packets).await?;
    assert_eq!(destination, node);
    assert!(matches!(ping.body, KrpcBody::Query(KrpcQuery::Ping(_))));
    let mut reply = KrpcReply {
        id: [1; 20],
        ..KrpcReply::default()
    };
    handle.handle_packet(
        node,
        &KrpcMessage {
            tid: ping.tid,
            body: KrpcBody::Reply(reply.clone()),
        }
        .encode()?,
    );
    let (destination, find) = next_query(&mut packets).await?;
    assert_eq!(destination, node);
    let KrpcBody::Query(KrpcQuery::FindNode { want, .. }) = find.body else {
        return Err(io::Error::other("expected a find_node request").into());
    };
    assert!(want.v4);
    assert!(!want.v6);
    reply.nodes6.push(KrpcNode {
        id: [2; 20],
        addr: CompactAddr::V6(SocketAddr6 {
            ip: std::net::Ipv6Addr::LOCALHOST.octets(),
            port: 12002,
        }),
    });
    reply.nodes.push(KrpcNode {
        id: [3; 20],
        addr: v4(public_candidate.port()),
    });
    handle.handle_packet(
        node,
        &KrpcMessage {
            tid: find.tid,
            body: KrpcBody::Reply(reply),
        }
        .encode()?,
    );
    assert_eq!(next_query(&mut packets).await?.0, public_candidate);

    let private = InfoHash::from_bytes([4; 20]);
    let public = InfoHash::from_bytes([5; 20]);
    handle.announce_torrent(private, port, true);
    handle.announce_torrent(public, port, false);
    let (destination, lookup) = next_query(&mut packets).await?;
    assert_eq!(destination, node);
    assert!(
        matches!(lookup.body, KrpcBody::Query(KrpcQuery::GetPeers { info_hash, .. }) if info_hash == public)
    );
    let reply = KrpcReply {
        id: [1; 20],
        values: vec![v4(12500)],
        ..KrpcReply::default()
    };
    handle.handle_packet(
        node,
        &KrpcMessage {
            tid: lookup.tid,
            body: KrpcBody::Reply(reply),
        }
        .encode()?,
    );
    let peers = timeout(Duration::from_secs(2), peer_events.recv())
        .await?
        .ok_or_else(|| io::Error::other("missing public peer event"))?;
    assert_eq!(peers.info_hash, public);
    assert_eq!(peers.peers, ["127.0.0.1:12500".parse::<SocketAddr>()?]);
    assert!(matches!(
        packets.try_recv(),
        Err(mpsc::error::TryRecvError::Empty)
    ));
    let directory = ConfinedDir::open_root(&temp.0, STRICT)?;
    assert!(
        !timeout(
            Duration::from_secs(2),
            handle.shutdown_save(&directory, true)
        )
        .await??
    );
    assert!(!temp.0.join("dht.dat").exists());
    tasks.shutdown().await;
    Ok(())
}

async fn next_query(
    rx: &mut mpsc::Receiver<tr_engine::net::udp_mux::UdpOutPacket>,
) -> Result<(SocketAddr, KrpcMessage), Box<dyn std::error::Error>> {
    let packet = timeout(Duration::from_secs(2), rx.recv())
        .await?
        .ok_or_else(|| io::Error::other("DHT UDP sender closed"))?;
    Ok((packet.destination, KrpcMessage::decode(&packet.payload)?))
}
