#![forbid(unsafe_code)]

use std::error::Error;
use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use bytes::Bytes;
use tr_codec::{InfoHash, PeerId};
use tr_engine::net::FamilyPolicy;
use tr_engine::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
use tr_engine::peer::io::{PeerIo, PeerTransport};
use tr_engine::peer::utp::{UTP_IN_FLIGHT_LIMIT, UtpStream};
use tr_engine::peer::{
    PeerAddr, PeerConnection, PeerConnectionId, PeerDirection, PeerIoCommand, PeerIoEvent,
    PeerIoEvents, PeerIoMailbox, TransportKind, peer_io_channels, peer_io_event_channel,
};
use tr_engine::spawner::ReactorTasks;
use tr_engine::torrent::TorrentId;

#[path = "utp_loopback/network.rs"]
mod network;

use network::Network;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
const NETWORK_TIMEOUT: Duration = Duration::from_secs(12);
const RECEIVE_WINDOW: usize = 256 * 1024;

fn peer_io(
    stream: UtpStream,
    remote: SocketAddr,
    direction: PeerDirection,
    tasks: &mut ReactorTasks<()>,
) -> TestResult<(PeerIoMailbox, PeerIoEvents)> {
    let addr = PeerAddr::new(remote)?;
    let torrent = HandshakeTorrent {
        torrent: TorrentId(2),
        info_hash: InfoHash::from_bytes([5; 20]),
        peer_id: PeerId::from_bytes([1; 20]),
        private: false,
    };
    let outcome = HandshakeOutcome {
        torrent,
        peer: addr,
        peer_id: PeerId::from_bytes([2; 20]),
        flags: Default::default(),
        transport: TransportKind::Utp,
        direction,
        crypto: HandshakeCrypto::Plaintext,
        buffered: Bytes::new(),
    };
    let connection = PeerConnection {
        id: PeerConnectionId(stream.id().0),
        torrent: torrent.torrent,
        addr,
        transport: TransportKind::Utp,
        direction,
    };
    let transport = PeerTransport::utp(stream, addr, FamilyPolicy::V4Only)?;
    let (events, rx) = peer_io_event_channel();
    let (mailbox, channels) = peer_io_channels(events);
    PeerIo::new(connection, transport, outcome, channels)?.start(tasks)?;
    Ok((mailbox, rx))
}

fn command(mailbox: &PeerIoMailbox, cmd: PeerIoCommand) -> io::Result<()> {
    mailbox
        .try_send(cmd)
        .map_err(|error| io::Error::other(error.to_string()))
}

fn write(mailbox: &PeerIoMailbox, bytes: Bytes) -> TestResult {
    command(
        mailbox,
        PeerIoCommand::Bandwidth {
            read: 0,
            write: bytes.len(),
        },
    )?;
    command(
        mailbox,
        PeerIoCommand::Write {
            data: bytes,
            upload_credit: 0,
            is_piece: false,
        },
    )?;
    Ok(())
}

fn consume(events: &mut PeerIoEvents, output: &mut Vec<u8>) -> TestResult {
    while let Ok(event) = events.try_recv() {
        match event {
            PeerIoEvent::Read { bytes, .. } => output.extend_from_slice(&bytes),
            PeerIoEvent::Closed { error, .. } => {
                return Err(error
                    .unwrap_or_else(|| io::Error::other("uTP peer closed early"))
                    .into());
            }
            _ => {}
        }
    }
    Ok(())
}

fn payload(len: usize) -> Bytes {
    (0..len)
        .map(|offset| (offset % 251) as u8)
        .collect::<Vec<_>>()
        .into()
}

#[tokio::test(flavor = "current_thread")]
async fn kernel_udp_window_reopens_when_peer_io_gets_a_read_grant() -> TestResult {
    let mut network = Network::start(false).await?;
    let (client, server) = network.connect().await?;
    let mut tasks = ReactorTasks::default();
    let mut received = Vec::new();
    let (writer, _sent) = peer_io(
        client,
        network.right.address,
        PeerDirection::Outbound,
        &mut tasks,
    )?;
    let (reader, mut events) = peer_io(
        server,
        network.left.address,
        PeerDirection::Inbound,
        &mut tasks,
    )?;
    command(&reader, PeerIoCommand::ReadAllowance(0))?;
    tokio::task::yield_now().await;
    let data = payload(RECEIVE_WINDOW + 16_384);
    write(&writer, data.clone())?;
    network
        .until(|network| Ok((network.left.window == Some(0)).then_some(())))
        .await?;
    assert_eq!(network.right.mux.buffered(), RECEIVE_WINDOW);
    consume(&mut events, &mut received)?;
    assert!(received.is_empty());
    assert_eq!(network.right.read_drains, 0);

    let grant = 4_096;
    command(&reader, PeerIoCommand::ReadAllowance(grant))?;
    network
        .until(|network| {
            consume(&mut events, &mut received)?;
            Ok((received.len() == grant && network.left.reopened).then_some(()))
        })
        .await?;
    assert!(network.right.read_drains > 0);
    assert_eq!(
        received.as_slice(),
        data.get(..grant)
            .ok_or_else(|| io::Error::other("short fixture"))?
    );

    command(&reader, PeerIoCommand::ReadAllowance(data.len() - grant))?;
    network
        .until(|network| {
            consume(&mut events, &mut received)?;
            Ok((received.len() == data.len() && network.right.mux.buffered() == 0).then_some(()))
        })
        .await?;
    assert_eq!(received.as_slice(), data.as_ref());
    tasks.shutdown().await;
    network.shutdown().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn relay_udp_recovers_a_missing_segment_using_a_variable_sack() -> TestResult {
    let mut network = Network::start(true).await?;
    let (client, server) = network.connect().await?;
    let mut tasks = ReactorTasks::default();
    let (writer, _sent) = peer_io(
        client,
        network.right.address,
        PeerDirection::Outbound,
        &mut tasks,
    )?;
    let (reader, mut events) = peer_io(
        server,
        network.left.address,
        PeerDirection::Inbound,
        &mut tasks,
    )?;
    let mut received = Vec::new();
    let warmup = payload(32 * 1024);
    let data = payload(96 * 1024);
    command(
        &reader,
        PeerIoCommand::ReadAllowance(warmup.len() + data.len()),
    )?;
    write(&writer, warmup.clone())?;
    network
        .until(|_| {
            consume(&mut events, &mut received)?;
            Ok((received.len() == warmup.len()).then_some(()))
        })
        .await?;
    assert_eq!(received.as_slice(), warmup.as_ref());
    received.clear();
    network
        .relay
        .as_mut()
        .ok_or_else(|| io::Error::other("missing UDP relay"))?
        .armed = true;
    write(&writer, data.clone())?;
    network
        .until(|_| {
            consume(&mut events, &mut received)?;
            Ok((received.len() == data.len()).then_some(()))
        })
        .await?;
    assert_eq!(received.as_slice(), data.as_ref());
    let relay = network
        .relay
        .as_ref()
        .ok_or_else(|| io::Error::other("missing UDP relay"))?;
    assert!(relay.dropped.is_some());
    assert!(relay.saw_retransmission);
    assert!(relay.extended_sack);
    tasks.shutdown().await;
    network.shutdown().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn utp_inflight_cap_is_shared_across_established_connections() -> TestResult {
    let mut network = Network::start(false).await?;
    let (a, _remote_a) = network.connect().await?;
    let (b, _remote_b) = network.connect().await?;
    let half = Bytes::from(vec![0; UTP_IN_FLIGHT_LIMIT / 2]);
    assert_eq!(UTP_IN_FLIGHT_LIMIT, 12 * 1024 * 1024);
    a.try_write(half.clone())?;
    b.try_write(half)?;
    for _ in 0..2 {
        let command = network.left.commands.try_recv()?;
        network
            .left
            .mux
            .handle_command(command, network.now())
            .map_err(|(_, error)| error)?;
    }
    assert_eq!(network.left.mux.buffered(), UTP_IN_FLIGHT_LIMIT);
    b.try_write(Bytes::from_static(b"x"))?;
    let overflow = network.left.commands.try_recv()?;
    let denied = network.left.mux.handle_command(overflow, network.now());
    assert!(matches!(denied, Err((_, error)) if error.kind() == io::ErrorKind::WouldBlock));
    assert_eq!(network.left.mux.buffered(), UTP_IN_FLIGHT_LIMIT);
    network.shutdown().await;
    Ok(())
}
