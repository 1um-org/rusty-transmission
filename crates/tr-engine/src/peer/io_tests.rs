#![forbid(unsafe_code)]

use std::io;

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
        source: crate::peer::PeerSource::Incoming,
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

#[tokio::test(flavor = "current_thread")]
async fn framed_io_recovers_after_tight_rate_limit_uncap_and_chunk_boundary() -> TestResult {
    use super::{READ_CHUNK, framed_ready_len};
    // Frame with payload == READ_CHUNK has wire total READ_CHUNK + 4 and must stream immediately.
    let mut rem = 0usize;
    let mut chunk_frame = Vec::with_capacity(READ_CHUNK + 4);
    chunk_frame.extend_from_slice(&(READ_CHUNK as u32).to_be_bytes());
    chunk_frame.resize(READ_CHUNK + 4, 0x33);
    assert_eq!(
        framed_ready_len(
            chunk_frame.get(..READ_CHUNK).unwrap_or_default(),
            usize::MAX,
            &mut rem
        ),
        READ_CHUNK
    );
    assert_eq!(rem, 4);
    assert_eq!(
        framed_ready_len(
            chunk_frame.get(READ_CHUNK..).unwrap_or_default(),
            usize::MAX,
            &mut rem
        ),
        4
    );
    assert_eq!(rem, 0);

    // Live TCP framed transition: tight rate limits (including 2-byte sub-header grant) -> uncap.
    let mut wire = Vec::new();
    for i in 0u8..4 {
        wire.extend_from_slice(&(9 + 16_384u32).to_be_bytes());
        wire.push(7);
        wire.extend_from_slice(&u32::from(i).to_be_bytes());
        wire.extend_from_slice(&0u32.to_be_bytes());
        wire.extend(std::iter::repeat_n(i, 16_384));
    }
    let (mut io, mut server, mailbox, mut events) = make_framed_io(Bytes::new()).await?;
    let expected = wire.clone();
    let writer = async move {
        server.write_all(&wire).await?;
        server.shutdown().await?;
        Ok::<(), io::Error>(())
    };
    let reader = async {
        let mut got = Vec::with_capacity(expected.len());
        for grant in [1_000usize, 0, 16_399, 2, 0, usize::MAX] {
            mailbox.try_send(PeerIoCommand::Bandwidth {
                read: grant,
                write: usize::MAX,
            })?;
            if grant == usize::MAX {
                while got.len() < expected.len() {
                    got.extend_from_slice(&recv_read(&mut events).await?);
                }
            } else if grant >= 4 {
                got.extend_from_slice(&recv_read(&mut events).await?);
            }
        }
        mailbox.try_send(PeerIoCommand::Close)?;
        Ok::<Vec<u8>, Box<dyn std::error::Error>>(got)
    };
    let (pump_res, write_res, read_res) = tokio::join!(io.pump(), writer, reader);
    pump_res?;
    write_res?;
    assert_eq!(read_res?, expected);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn idle_utp_read_buf_stays_zero_until_bytes_arrive_and_releases_after_drain() -> TestResult {
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    use std::task::{Context, Poll, Waker};

    use bytes::BytesMut;

    use super::{Progress, poll_progress};
    use crate::peer::utp::{UtpConnectionId, UtpStream, UtpStreamCmd, command_channel};

    let (cmd_tx, mut cmd_rx) = command_channel();
    let (stream, feed) = UtpStream::channel(UtpConnectionId(7), cmd_tx);
    let peer = PeerAddr::new(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 51413))?;
    let mut transport = PeerTransport::utp(stream, peer, FamilyPolicy::V4Only)?;
    let (mut flushing, mut read_buf, mut frame_rem) = (false, BytesMut::new(), 0usize);
    let mut crypto = HandshakeCrypto::Plaintext;
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);

    // 1. Idle uTP peer must not reserve any read_buf capacity before bytes arrive.
    let p = poll_progress(
        &mut cx,
        &mut transport,
        &mut flushing,
        (&mut read_buf, &mut frame_rem, true),
        64 * 1024,
        None,
        &mut crypto,
    );
    assert!(matches!(p, Poll::Pending));
    assert_eq!((read_buf.len(), read_buf.capacity()), (0, 0));

    // 2. Partial frame buffers only while incomplete; once completed & drained, capacity returns to 0.
    feed.try_send(Bytes::from_static(&[0, 0, 0, 5, 4]))?;
    let p = poll_progress(
        &mut cx,
        &mut transport,
        &mut flushing,
        (&mut read_buf, &mut frame_rem, true),
        64 * 1024,
        None,
        &mut crypto,
    );
    assert!(matches!(p, Poll::Pending));
    assert_eq!(read_buf.len(), 5);
    assert!(read_buf.capacity() > 0);

    // Deliver remainder of Have(7) + KeepAlive in two chunks (burst drain).
    feed.try_send(Bytes::from_static(&[0, 0, 0, 7]))?;
    feed.try_send(Bytes::from_static(&[0, 0, 0, 0]))?;
    let p = poll_progress(
        &mut cx,
        &mut transport,
        &mut flushing,
        (&mut read_buf, &mut frame_rem, true),
        64 * 1024,
        None,
        &mut crypto,
    );
    match p {
        Poll::Ready(Ok(Progress::Read(bytes))) => {
            assert_eq!(bytes.as_ref(), &[0, 0, 0, 5, 4, 0, 0, 0, 7, 0, 0, 0, 0]);
        }
        _ => return Err("expected complete frames".into()),
    }
    assert_eq!((read_buf.len(), read_buf.capacity()), (0, 0));

    // 3. Bursty multi-packet transfer (2 full 16 KiB Piece frames across 24 packets) parses cleanly
    //    and releases read_buf back to 0 B once fully drained.
    let mut wire = Vec::new();
    for i in 0u8..2 {
        wire.extend_from_slice(&(9 + 16_384u32).to_be_bytes());
        wire.push(7);
        wire.extend_from_slice(&u32::from(i).to_be_bytes());
        wire.extend_from_slice(&0u32.to_be_bytes());
        wire.extend(std::iter::repeat_n(i + 1, 16_384));
    }
    for chunk in wire.chunks(1400) {
        feed.try_send(Bytes::copy_from_slice(chunk))?;
    }
    let mut got = Vec::with_capacity(wire.len());
    while got.len() < wire.len() {
        let step = poll_progress(
            &mut cx,
            &mut transport,
            &mut flushing,
            (&mut read_buf, &mut frame_rem, true),
            usize::MAX,
            None,
            &mut crypto,
        );
        match step {
            Poll::Ready(Ok(Progress::Read(b))) => got.extend_from_slice(&b),
            _ => return Err("expected burst piece frame".into()),
        }
    }
    assert_eq!(got, wire);
    assert_eq!((read_buf.len(), read_buf.capacity()), (0, 0));

    // 4. Subsequent idle poll keeps 0 capacity and emits ReadDrained to Mux.
    let idle = poll_progress(
        &mut cx,
        &mut transport,
        &mut flushing,
        (&mut read_buf, &mut frame_rem, true),
        64 * 1024,
        None,
        &mut crypto,
    );
    assert!(matches!(idle, Poll::Pending));
    assert_eq!((read_buf.len(), read_buf.capacity()), (0, 0));
    let cmd = cmd_rx.try_recv()?;
    assert!(matches!(cmd.command, UtpStreamCmd::ReadDrained));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn small_control_writes_coalesce_until_read_and_never_drop_bytes() -> TestResult {
    use tokio::io::AsyncReadExt as _;

    let (mut io, mut server, mailbox, mut events) = make_framed_io(Bytes::new()).await?;
    let drive = async {
        mailbox.try_send(PeerIoCommand::Bandwidth {
            read: usize::MAX,
            write: usize::MAX,
        })?;
        for idx in 0u32..4 {
            let mut req = Vec::with_capacity(17);
            req.extend_from_slice(&13u32.to_be_bytes());
            req.push(6);
            req.extend_from_slice(&idx.to_be_bytes());
            req.extend_from_slice(&0u32.to_be_bytes());
            req.extend_from_slice(&16_384u32.to_be_bytes());
            mailbox.try_send(PeerIoCommand::Write {
                data: Bytes::from(req),
                upload_credit: 0,
                is_piece: false,
            })?;
        }
        let mut got = [0u8; 68];
        server.read_exact(&mut got).await?;
        assert!(matches!(
            events.try_recv(),
            Err(tokio::sync::mpsc::error::TryRecvError::Empty)
        ));
        server.write_all(&[0, 0, 0, 1, 0]).await?;
        let first = events.recv().await.ok_or("expected coalesced Written")?;
        assert!(matches!(
            first,
            PeerIoEvent::Written {
                bytes: 68,
                upload_credit: 0,
                piece_bytes: 0,
                ..
            }
        ));
        let second = events.recv().await.ok_or("expected Read after Written")?;
        assert!(
            matches!(second, PeerIoEvent::Read { ref bytes, .. } if bytes.as_ref() == [0, 0, 0, 1, 0])
        );
        mailbox.try_send(PeerIoCommand::Close)?;
        Ok::<(), Box<dyn std::error::Error>>(())
    };
    let (pump_res, drive_res) = tokio::join!(io.pump(), drive);
    pump_res?;
    drive_res?;
    Ok(())
}
