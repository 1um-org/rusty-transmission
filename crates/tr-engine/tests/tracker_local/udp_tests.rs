#![forbid(unsafe_code)]

use std::error::Error;
use std::io;
use std::net::SocketAddr;
use std::time::Instant;

use tokio::net::UdpSocket;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tr_codec::PeerId;
use tr_codec::wire::tracker_dht::{UdpAnnounceReq, UdpEvent, UdpResponse};
use tr_engine::EngineError;
use tr_engine::discovery::tracker_udp::{TrackerRequest, UdpOptions, UdpOutcome, UdpTracker};
use tr_engine::net::FamilyPolicy;
use tr_engine::net::udp_mux::{UdpOutPacket, UdpTx};
use tr_engine::seams::RngMode;

use super::{COMPAT, HASH, PEER, STRICT, TIMEOUT, TestResult};

async fn run_udp_step(
    client: &UdpSocket,
    server: &UdpSocket,
    queue: &mut mpsc::Receiver<UdpOutPacket>,
    action: u32,
    payload: &[u8],
) -> Result<(SocketAddr, Vec<u8>), Box<dyn Error>> {
    let packet = timeout(TIMEOUT, queue.recv())
        .await?
        .ok_or_else(|| io::Error::other("missing tracker datagram"))?;
    client.send_to(&packet.payload, packet.destination).await?;
    let mut buffer = [0; 256];
    let (len, source) = timeout(TIMEOUT, server.recv_from(&mut buffer)).await??;
    let request = buffer
        .get(..len)
        .ok_or_else(|| io::Error::other("invalid packet length"))?;
    assert_eq!(request.get(8..12), Some(action.to_be_bytes().as_slice()));
    let transaction = request
        .get(12..16)
        .ok_or_else(|| io::Error::other("missing transaction ID"))?;
    assert_eq!(
        len,
        match action {
            0 => 16,
            1 => 98,
            _ => 36,
        }
    );
    let mut reply = action.to_be_bytes().to_vec();
    reply.extend_from_slice(transaction);
    reply.extend_from_slice(payload);
    server.send_to(&reply, source).await?;
    let (len, peer) = timeout(TIMEOUT, client.recv_from(&mut buffer)).await??;
    let bytes = buffer
        .get(..len)
        .ok_or_else(|| io::Error::other("invalid packet length"))?;
    Ok((peer, bytes.to_vec()))
}

#[tokio::test(flavor = "current_thread")]
async fn udp_tracker_connect_announce_and_scrape_with_strict_proxy_gate() -> TestResult {
    let server = UdpSocket::bind("127.0.0.1:0").await?;
    let client = UdpSocket::bind("127.0.0.1:0").await?;
    let destination = server.local_addr()?;
    let (tx, mut queue) = UdpTx::channel();
    let mut rng = RngMode::Seeded(14);
    let mut tracker = UdpTracker::default();
    let strict = UdpOptions {
        family: FamilyPolicy::V4Only,
        profile: STRICT,
        proxied: true,
        now: Instant::now(),
    };
    let announce = UdpAnnounceReq {
        conn_id: 0,
        tid: 0,
        info_hash: HASH,
        peer_id: PeerId::from_bytes(PEER),
        down: 3,
        left: 2,
        up: 5,
        event: UdpEvent::Started,
        ip_v4: 0,
        key: 7,
        num_want: 80,
        port: 51413,
    };
    assert!(matches!(
        tracker.begin(
            &tx,
            &mut rng,
            destination,
            TrackerRequest::Announce(announce),
            strict
        ),
        Err(EngineError::PrivacyBlocked(_))
    ));
    assert!(queue.is_empty());
    let compat = UdpOptions {
        profile: COMPAT,
        ..strict
    };
    let expected = tracker.begin(
        &tx,
        &mut rng,
        destination,
        TrackerRequest::Announce(announce),
        compat,
    )?;
    let (peer, packet) =
        run_udp_step(&client, &server, &mut queue, 0, &17_u64.to_be_bytes()).await?;
    assert!(
        tracker
            .receive(&tx, peer, &packet, Instant::now())
            .is_none()
    );
    let (peer, packet) = run_udp_step(
        &client,
        &server,
        &mut queue,
        1,
        &[
            0, 0, 0, 60, 0, 0, 0, 2, 0, 0, 0, 1, 127, 0, 0, 1, 0x51, 0x11,
        ],
    )
    .await?;
    assert!(
        matches!(tracker.receive(&tx, peer, &packet, Instant::now()), Some(UdpOutcome { transaction, result: Ok(UdpResponse::Announce { interval: 60, peers, .. }), .. }) if transaction == expected && peers.len() == 1)
    );
    let expected = tracker.begin(
        &tx,
        &mut rng,
        destination,
        TrackerRequest::Scrape(vec![HASH]),
        compat,
    )?;
    let (peer, packet) = run_udp_step(
        &client,
        &server,
        &mut queue,
        2,
        &[0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3],
    )
    .await?;
    assert!(
        matches!(tracker.receive(&tx, peer, &packet, Instant::now()), Some(UdpOutcome { transaction, result: Ok(UdpResponse::Scrape { entries, .. }), .. }) if transaction == expected && entries == [[1, 2, 3]])
    );
    assert!(queue.is_empty());
    Ok(())
}
