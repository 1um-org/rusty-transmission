#![forbid(unsafe_code)]

use bytes::Bytes;
use tokio::io::AsyncWriteExt as _;
use tokio::net::{TcpListener, TcpStream};
use tr_codec::{InfoHash, PeerId};

use super::{PeerIo, PeerTransport};
use crate::net::FamilyPolicy;
use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
use crate::peer::{
    PeerAddr, PeerConnection, PeerConnectionId, PeerDirection, PeerIoCommand, PeerIoEvent,
    PeerIoEvents, PeerIoMailbox, TransportKind, peer_io_channels, peer_io_event_channel,
};
use crate::torrent::TorrentId;

type TestResult = Result<(), Box<dyn std::error::Error>>;

async fn make_framed_io(
    buffered: Bytes,
) -> Result<(PeerIo, TcpStream, PeerIoMailbox, PeerIoEvents), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let remote = listener.local_addr()?;
    let (client, (server, _)) = tokio::try_join!(TcpStream::connect(remote), listener.accept())?;
    let peer = PeerAddr::new(remote)?;
    let transport = PeerTransport::tcp(client, peer, FamilyPolicy::V4Only)?;
    let conn = PeerConnection {
        id: PeerConnectionId(1),
        torrent: TorrentId(1),
        addr: peer,
        transport: TransportKind::Tcp,
        direction: PeerDirection::Outbound,
    };
    let hs = HandshakeOutcome {
        torrent: HandshakeTorrent {
            torrent: TorrentId(1),
            info_hash: InfoHash([1; 20]),
            peer_id: PeerId([2; 20]),
            private: false,
        },
        peer,
        peer_id: PeerId([3; 20]),
        flags: Default::default(),
        transport: TransportKind::Tcp,
        direction: PeerDirection::Outbound,
        crypto: HandshakeCrypto::Plaintext,
        buffered,
    };
    let (ev_tx, ev_rx) = peer_io_event_channel();
    let (mailbox, channels) = peer_io_channels(ev_tx);
    let io = PeerIo::new(conn, transport, hs, channels)?.framed();
    Ok((io, server, mailbox, ev_rx))
}

async fn recv_read(events: &mut PeerIoEvents) -> Result<Bytes, Box<dyn std::error::Error>> {
    match events.recv().await.ok_or("missing peer event")? {
        PeerIoEvent::Read { bytes, .. } => Ok(bytes),
        _ => Err("expected Read event".into()),
    }
}

#[tokio::test(flavor = "current_thread")]
async fn read_allowance_saturates_to_zero_on_allowance_drop_and_short_read_eof() -> TestResult {
    // 10 bytes of an incomplete 24-byte wire frame buffered before allowance drops below chunk len.
    let partial = Bytes::from_static(&[0, 0, 0, 20, 1, 2, 3, 4, 5, 6]);
    let (mut io, mut server, mailbox, mut events) = make_framed_io(partial).await?;
    server.write_all(&[7, 8]).await?;
    server.shutdown().await?;
    drop(server);

    let drive = async {
        mailbox.try_send(PeerIoCommand::ReadAllowance(6))?;
        assert_eq!(recv_read(&mut events).await?.as_ref(), &[0, 0, 0, 20, 1, 2]);
        mailbox.try_send(PeerIoCommand::ReadAllowance(4))?;
        assert_eq!(recv_read(&mut events).await?.as_ref(), &[3, 4, 5, 6]);
        mailbox.try_send(PeerIoCommand::ReadAllowance(2))?;
        assert_eq!(recv_read(&mut events).await?.as_ref(), &[7, 8]);
        mailbox.try_send(PeerIoCommand::Close)?;
        Ok::<(), Box<dyn std::error::Error>>(())
    };
    let (pump_res, drive_res) = tokio::join!(io.pump(), drive);
    pump_res?;
    drive_res?;
    assert_eq!(io.read_allowance, 0);

    // Truncated <4-byte header followed immediately by EOF must not panic or underflow.
    let (mut eof_io, mut eof_server, eof_box, mut eof_events) =
        make_framed_io(Bytes::new()).await?;
    eof_server.write_all(&[0, 0, 0]).await?;
    eof_server.shutdown().await?;
    drop(eof_server);

    let drive_eof = async {
        eof_box.try_send(PeerIoCommand::ReadAllowance(4))?;
        assert_eq!(recv_read(&mut eof_events).await?.as_ref(), &[0, 0, 0]);
        Ok::<(), Box<dyn std::error::Error>>(())
    };
    let (eof_pump, eof_drive) = tokio::join!(eof_io.pump(), drive_eof);
    eof_pump?;
    eof_drive?;
    assert!(eof_io.read_allowance <= 1);
    Ok(())
}
