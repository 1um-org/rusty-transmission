#![forbid(unsafe_code)]

use std::error::Error;
use std::io;
use std::time::Duration;

use bytes::{Bytes, BytesMut};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;
use tr_codec::wire::UT_METADATA_ID;
use tr_codec::wire::bt_msg::{BtMsg, encode};
use tr_codec::{InfoHash, PeerId};
use tr_engine::net::FamilyPolicy;
use tr_engine::peer::handshake::mse::{DhPool, drive_mse_handshake};
use tr_engine::peer::handshake::{
    EncryptionMode, HandshakeAttempt, HandshakeCrypto, HandshakeMediator, HandshakeOutcome,
    HandshakeTorrent,
};
use tr_engine::peer::io::{PeerIo, PeerTransport};
use tr_engine::peer::wire::inbound::{Inbound, InboundFrame};
use tr_engine::peer::wire::outbound::{Outbound, QueueStatus};
use tr_engine::peer::wire::{PeerWire, UploadCredit, WireEvent, WireOptions};
use tr_engine::peer::{
    BlockRequest, PeerAddr, PeerConnection, PeerConnectionId, PeerDirection, PeerIoCommand,
    PeerIoEvent, PeerIoEvents, PeerIoMailbox, TransportKind, peer_io_channels,
    peer_io_event_channel,
};
use tr_engine::seams::RngMode;
use tr_engine::spawner::ReactorTasks;
use tr_engine::torrent::TorrentId;

#[path = "peer_handshake_mse/scheduler_tests.rs"]
mod scheduler_tests;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
const TIMEOUT: Duration = Duration::from_secs(6);
const HASH: InfoHash = InfoHash::from_bytes([4; 20]);
const OPTIONS: WireOptions = WireOptions {
    dht_enabled: true,
    pex_enabled: true,
};

struct Mediator(HandshakeTorrent);

impl HandshakeMediator for Mediator {
    fn lookup(&self, hash: &InfoHash) -> Option<HandshakeTorrent> {
        (*hash == HASH).then_some(self.0)
    }

    fn lookup_obfuscated(&self, hash: &[u8; 20]) -> Option<HandshakeTorrent> {
        (*hash == self.0.obfuscated_hash()).then_some(self.0)
    }

    fn allows_dht(&self, _: TorrentId, _: PeerAddr) -> bool {
        true
    }
    fn set_utp_failed(&mut self, _: InfoHash, _: PeerAddr) {}
}

async fn exchange_handshake(
    mut stream: TcpStream,
    direction: PeerDirection,
    mode: EncryptionMode,
    private: bool,
    tag: u8,
) -> TestResult<(TcpStream, HandshakeOutcome)> {
    let attempt = HandshakeAttempt {
        peer: PeerAddr::new(stream.peer_addr()?)?,
        transport: TransportKind::Tcp,
        direction,
        expected_hash: (direction == PeerDirection::Outbound).then_some(HASH),
    };
    let local = HandshakeTorrent {
        torrent: TorrentId(1),
        info_hash: HASH,
        peer_id: PeerId::from_bytes([tag; 20]),
        private,
    };
    let outcome = drive_mse_handshake(
        &mut stream,
        attempt,
        mode,
        &Mediator(local),
        &mut DhPool::default(),
        &mut RngMode::Seeded(u64::from(tag)),
        false,
    )
    .await?;
    Ok((stream, outcome))
}

async fn peers(
    mode: EncryptionMode,
    private: bool,
) -> TestResult<[(TcpStream, HandshakeOutcome); 2]> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let (client, server) = timeout(TIMEOUT, async {
        tokio::join!(
            async {
                let socket = TcpStream::connect(address).await?;
                exchange_handshake(socket, PeerDirection::Outbound, mode, private, 1).await
            },
            async {
                let (socket, _) = listener.accept().await?;
                exchange_handshake(socket, PeerDirection::Inbound, mode, private, 2).await
            }
        )
    })
    .await?;
    let client = client?;
    let server = server?;
    assert_eq!(client.1.peer_id, PeerId::from_bytes([2; 20]));
    assert_eq!(server.1.peer_id, PeerId::from_bytes([1; 20]));
    Ok([client, server])
}

fn peer_io(
    socket: TcpStream,
    outcome: HandshakeOutcome,
    tasks: &mut ReactorTasks<()>,
) -> TestResult<(PeerIoMailbox, PeerIoEvents)> {
    let connection = PeerConnection {
        id: PeerConnectionId(1),
        torrent: outcome.torrent.torrent,
        addr: outcome.peer,
        transport: outcome.transport,
        direction: outcome.direction,
        source: tr_engine::peer::PeerSource::Incoming,
    };
    let transport = PeerTransport::tcp(socket, connection.addr, FamilyPolicy::V4Only)?;
    let (events, rx) = peer_io_event_channel();
    let (mailbox, channels) = peer_io_channels(events);
    PeerIo::new(connection, transport, outcome, channels)?.start(tasks)?;
    send(
        &mailbox,
        PeerIoCommand::Bandwidth {
            read: 65_536,
            write: 65_536,
        },
    )?;
    Ok((mailbox, rx))
}

fn send(mailbox: &PeerIoMailbox, command: PeerIoCommand) -> io::Result<()> {
    mailbox
        .try_send(command)
        .map_err(|error| io::Error::other(error.to_string()))
}

fn write(mailbox: &PeerIoMailbox, message: BtMsg<'_>) -> TestResult {
    let mut data = Vec::new();
    encode(&message, &mut data)?;
    Ok(send(
        mailbox,
        PeerIoCommand::Write {
            data: Bytes::from(data),
            upload_credit: 0,
            is_piece: false,
        },
    )?)
}

async fn read_frame(
    events: &mut PeerIoEvents,
    buffer: &mut BytesMut,
    inbound: &mut Inbound,
    wire: &mut PeerWire,
) -> TestResult<InboundFrame> {
    loop {
        let frame = inbound.receive(wire, buffer, OPTIONS, 100)?;
        if !matches!(frame, InboundFrame::Incomplete) {
            return Ok(frame);
        }
        match timeout(TIMEOUT, events.recv()).await? {
            Some(PeerIoEvent::Read { bytes, .. }) => buffer.extend_from_slice(&bytes),
            Some(PeerIoEvent::Closed { error, .. }) => {
                return Err(error
                    .unwrap_or_else(|| io::Error::other("peer closed"))
                    .into());
            }
            None => return Err(io::Error::other("peer event channel closed").into()),
            _ => {}
        }
    }
}

#[tokio::test(flavor = "current_thread")]
async fn tcp_plaintext_and_rc4_negotiate_and_exchange_piece_data() -> TestResult {
    for mode in [
        EncryptionMode::ClearPreferred,
        EncryptionMode::EncryptionRequired,
    ] {
        let [(client, outbound), (server, incoming)] = peers(mode, false).await?;
        for handshake in [&outbound, &incoming] {
            assert!(handshake.flags.dht);
            assert_eq!(
                matches!(handshake.crypto, HandshakeCrypto::Rc4(_)),
                mode == EncryptionMode::EncryptionRequired
            );
        }
        let mut client_wire = PeerWire::new(false, outbound.flags, 0);
        let mut server_wire = PeerWire::new(false, incoming.flags, 0);
        let mut tasks = ReactorTasks::default();
        let (client, mut client_events) = peer_io(client, outbound, &mut tasks)?;
        let (server, mut server_events) = peer_io(server, incoming, &mut tasks)?;
        let block = Bytes::from(vec![0xf2; 16_384]);
        let request = BtMsg::Request {
            index: 0,
            offset: 0,
            length: block.len() as u32,
        };
        write(&client, request)?;
        let result = read_frame(
            &mut server_events,
            &mut BytesMut::new(),
            &mut Inbound::new(Some(1)),
            &mut server_wire,
        )
        .await?;
        assert_eq!(
            result,
            InboundFrame::Event(WireEvent::Request(BlockRequest {
                piece: 0,
                offset: 0,
                length: 16_384
            }))
        );
        write(
            &server,
            BtMsg::Piece {
                index: 0,
                offset: 0,
                block: &block,
            },
        )?;
        let result = read_frame(
            &mut client_events,
            &mut BytesMut::new(),
            &mut Inbound::new(Some(1)),
            &mut client_wire,
        )
        .await?;
        assert_eq!(
            result,
            InboundFrame::Event(WireEvent::Piece {
                piece: 0,
                offset: 0,
                bytes: block
            })
        );
        tasks.shutdown().await;
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn private_tcp_peer_filters_dht_port_and_drops_metadata_before_parsing() -> TestResult {
    let [(client, outbound), (server, incoming)] =
        peers(EncryptionMode::EncryptionRequired, true).await?;
    assert!(!outbound.flags.dht && !incoming.flags.dht);
    let mut wire = PeerWire::new(true, incoming.flags, 0);
    let mut queue = Outbound::new(PeerConnectionId(1));
    assert_eq!(
        queue.enqueue(
            &wire,
            &mut UploadCredit::default(),
            OPTIONS,
            BtMsg::DhtPort(6881)
        )?,
        QueueStatus::Suppressed
    );
    let mut tasks = ReactorTasks::default();
    let (client, _client_events) = peer_io(client, outbound, &mut tasks)?;
    let (_server, mut server_events) = peer_io(server, incoming, &mut tasks)?;
    let mut inbound = Inbound::new(Some(1));
    let mut input = BytesMut::new();
    for message in [
        BtMsg::DhtPort(6881),
        BtMsg::Ltep {
            ext_id: UT_METADATA_ID,
            payload: b"?",
        },
    ] {
        write(&client, message)?;
        assert_eq!(
            read_frame(&mut server_events, &mut input, &mut inbound, &mut wire).await?,
            InboundFrame::Ignored
        );
    }
    tasks.shutdown().await;
    Ok(())
}
