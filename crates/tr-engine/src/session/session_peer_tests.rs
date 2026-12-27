#![forbid(unsafe_code)]

use std::net::SocketAddr;

use bytes::Bytes;
use tokio::sync::mpsc;
use tr_codec::{InfoHash, PeerId, wire::bt_msg::BtMsg};

use crate::disk::{MoveJournal, MovePhase, cache::BlockPool};
use crate::net::FamilyPolicy;
use crate::net::udp_mux::{UdpOutPacket, UdpTx};
use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
use crate::peer::utp::pkt::{Packet, PacketKind};
use crate::peer::utp::*;
use crate::peer::{io::PeerTransport, mgr::PeerManager, wire::PEER_IO_COMMAND_CAPACITY, *};
use crate::seams::RngMode;
use crate::session::actor::{accepts_wire, apply_utp_command, close_conn};
use crate::session::on_peer::{PeerBook, PeerControl};
use crate::spawner::ReactorTasks;
use crate::torrent::{Torrent, TorrentId, TorrentState, state::TorrentEntry};

use super::TestResult;
use crate::session::on_peer::effective_peer_limit;

#[test]
fn late_peer_events_are_ignored_during_stop_and_relocation() {
    let hash = InfoHash::from_bytes([6; 20]);
    let t = Torrent::from_magnet(TorrentId(1), hash);
    let mut entry = TorrentEntry::new(t, String::new(), None, 1);
    assert!(!accepts_wire(&entry));
    entry.torrent.state = TorrentState::Running;
    assert!(accepts_wire(&entry));
    entry.flags.is_deleting = true;
    assert!(!accepts_wire(&entry));
    entry.flags.is_deleting = false;
    entry.torrent.state = TorrentState::Relocating(MoveJournal {
        info_hash: hash,
        source_root: "/downloads/a".into(),
        destination_root: "/downloads/b".into(),
        files: Vec::new(),
        phase: MovePhase::Copying,
    });
    assert!(!accepts_wire(&entry));
}

struct TestMux {
    mux: Mux,
    output: mpsc::Receiver<UdpOutPacket>,
    commands: UtpCommandRx,
    addr: SocketAddr,
}

type MuxPair = (TestMux, TestMux, UtpConnectionId, UtpStream);

impl TestMux {
    fn pair(s1: u64, s2: u64) -> TestResult<MuxPair> {
        let mk = |seed: u64| -> TestResult<Self> {
            let (tx, output) = UdpTx::channel();
            let (mux, commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(seed));
            let addr = format!("127.0.0.1:{}", 5000 + seed).parse()?;
            Ok(Self {
                mux,
                output,
                commands,
                addr,
            })
        };
        let (mut client, mut server) = (mk(s1)?, mk(s2)?);
        let id = client.mux.connect(server.addr, 0)?;
        client.forward(&mut server, 1);
        server.forward(&mut client, 2);
        let out = client.stream()?;
        Ok((client, server, id, out))
    }

    fn forward(&mut self, remote: &mut Self, now: u64) {
        while let Ok(packet) = self.output.try_recv() {
            assert_eq!(packet.destination, remote.addr);
            assert!(remote.mux.handle_packet(self.addr, &packet.payload, now));
        }
    }

    fn stream(&mut self) -> TestResult<UtpStream> {
        self.mux
            .drain_events()
            .into_iter()
            .find_map(|event| match event {
                UtpEvent::Connected { stream, .. } => Some(stream),
                _ => None,
            })
            .ok_or_else(|| "missing uTP stream".into())
    }

    fn recv_kind(&mut self) -> TestResult<PacketKind> {
        let packet = self.output.try_recv()?;
        Ok(Packet::decode(&packet.payload)?.header.kind)
    }
}

#[test]
fn actor_releases_utp_window_and_closes_when_peer_mailbox_is_full() -> TestResult {
    let (mut client, mut server, connection, outgoing) = TestMux::pair(3, 4)?;
    assert_eq!(outgoing.id(), connection);
    outgoing.try_write(Bytes::from_static(b"fixture"))?;
    let write = client.commands.try_recv()?;
    assert!(apply_utp_command(&mut client.mux, write, 3).is_ok());
    client.mux.tick(4);
    client.forward(&mut server, 5);
    let mut incoming = server.stream()?;
    assert_eq!(server.mux.buffered(), 7);
    assert_eq!(incoming.try_recv()?, Bytes::from_static(b"fixture"));
    incoming.read_drained()?;
    let drained = server.commands.try_recv()?;
    assert!(matches!(drained.command, UtpStreamCmd::ReadDrained));
    assert!(apply_utp_command(&mut server.mux, drained, 6).is_ok());
    assert_eq!(server.mux.buffered(), 0);
    server.mux.issue_deferred_acks();
    server.forward(&mut client, 7);
    assert_eq!(client.mux.buffered(), 0);

    let (mailbox, _peer) = peer_io_channels(peer_io_event_channel().0);
    for _ in 0..PEER_IO_COMMAND_CAPACITY {
        assert!(mailbox.try_send(PeerIoCommand::ReadAllowance(1)).is_ok());
    }
    assert!(mailbox.try_send(PeerIoCommand::Close).is_err());
    close_conn(&mut client.mux, connection, 8);
    client.mux.tick(9);
    assert_eq!(client.recv_kind()?, PacketKind::Fin);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn peer_book_full_mailbox_closes_utp_and_stopped_rejects_wire() -> TestResult {
    let (mut client, server, utp_id, outgoing) = TestMux::pair(5, 6)?;
    let (peer, tid, hash) = (PeerAddr::new(server.addr)?, TorrentId(2), InfoHash([8; 20]));
    let mut entry = TorrentEntry::new(Torrent::from_magnet(tid, hash), String::new(), None, 0);
    entry.torrent.state = TorrentState::Running;
    let hs = HandshakeOutcome {
        torrent: HandshakeTorrent {
            torrent: tid,
            info_hash: hash,
            peer_id: PeerId([1; 20]),
            private: false,
        },
        peer,
        peer_id: PeerId([2; 20]),
        flags: Default::default(),
        transport: TransportKind::Utp,
        direction: PeerDirection::Outbound,
        crypto: HandshakeCrypto::Plaintext,
        buffered: Default::default(),
    };
    let mut mgr = PeerManager::new(200, FamilyPolicy::V4Only);
    let (mut bw, mut pool) = (Default::default(), BlockPool::new());
    let mut ctrl = PeerControl {
        manager: &mut mgr,
        bandwidth: &mut bw,
        pool: &mut pool,
    };
    let (mut tasks, (tx, _rx)) = (ReactorTasks::default(), peer_io_event_channel());
    let (mut book, bl, opts) = (PeerBook::default(), Default::default(), Default::default());
    let tp = PeerTransport::utp(outgoing, peer, FamilyPolicy::V4Only)?;
    let id = book.attach(&mut ctrl, &entry, hs, tp, &bl, (&mut tasks, tx))?;
    assert_eq!(book.idle_scores(60_000), vec![(id, tid, 0)]);
    book.stamp_connected(id, 40_000);
    assert_eq!(book.idle_scores(40_500), vec![(id, tid, 500)]);
    let mut utp_ids = std::collections::BTreeMap::from([(id, utp_id)]);
    // `PeerBook::attach` already enqueued one `GrantBandwidth` command in `mailbox`.
    for _ in 0..(PEER_IO_COMMAND_CAPACITY - 1) {
        assert!(book.queue(&mut ctrl, id, BtMsg::KeepAlive, opts, 3)?);
    }
    assert!(!book.queue(&mut ctrl, id, BtMsg::KeepAlive, opts, 4)? && book.get(id).is_some());
    assert!(!book.queue(&mut ctrl, id, BtMsg::KeepAlive, opts, 30_004)? && book.get(id).is_none());
    close_conn(&mut client.mux, utp_ids.remove(&id).ok_or("orphan")?, 5);
    client.mux.tick(6);
    assert_eq!(client.recv_kind()?, PacketKind::Fin);
    let ev = PeerIoEvent::Closed {
        peer: id,
        error: None,
    };
    assert!(book.on_event(&mut ctrl, ev, opts, 7)?.is_empty());
    entry.torrent.state = TorrentState::Stopped;
    assert!(!accepts_wire(&entry));
    tasks.shutdown().await;
    Ok(())
}

#[test]
fn runtime_added_torrent_uses_session_peer_limit_default() -> TestResult {
    let raw = tr_codec::json::parse(br#"{"peer_limit_per_torrent":20}"#)?;
    let t = Torrent::from_magnet(TorrentId(1), InfoHash::from_bytes([6; 20]));
    let mut entry = TorrentEntry::new(t, String::new(), None, 1);
    assert_eq!(effective_peer_limit(&entry, &raw), 20);
    entry.resume.max_peers = Some(5);
    assert_eq!(effective_peer_limit(&entry, &raw), 5);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn sync_interest_restores_interested_after_pre_bitfield_dnd_sync() -> TestResult {
    let (_client, server, _utp_id, outgoing) = TestMux::pair(7, 8)?;
    let (peer, tid, hash) = (PeerAddr::new(server.addr)?, TorrentId(1), InfoHash([9; 20]));
    let mut entry = TorrentEntry::new(Torrent::from_magnet(tid, hash), String::new(), None, 0);
    entry.torrent.state = TorrentState::Running;
    let hs = HandshakeOutcome {
        torrent: HandshakeTorrent {
            torrent: tid,
            info_hash: hash,
            peer_id: PeerId([1; 20]),
            private: false,
        },
        peer,
        peer_id: PeerId([2; 20]),
        flags: Default::default(),
        transport: TransportKind::Utp,
        direction: PeerDirection::Outbound,
        crypto: HandshakeCrypto::Plaintext,
        buffered: Default::default(),
    };
    let mut mgr = PeerManager::new(200, FamilyPolicy::V4Only);
    let (mut bw, mut pool) = (Default::default(), BlockPool::new());
    let mut ctrl = PeerControl {
        manager: &mut mgr,
        bandwidth: &mut bw,
        pool: &mut pool,
    };
    let (mut tasks, (tx, _rx)) = (ReactorTasks::default(), peer_io_event_channel());
    let (mut book, bl, opts) = (PeerBook::default(), Default::default(), Default::default());
    let tp = PeerTransport::utp(outgoing, peer, FamilyPolicy::V4Only)?;
    let id = book.attach(&mut ctrl, &entry, hs, tp, &bl, (&mut tasks, tx))?;
    assert!(book.queue(&mut ctrl, id, BtMsg::Interested, opts, 1)?);
    let (mut wanted, have) = (
        tr_codec::bitfield::Bitfield::new(8),
        tr_codec::bitfield::Bitfield::new(8),
    );
    wanted.set_has_all();
    book.sync_dnd(&mut ctrl, tid, (&wanted, &have), opts, 2);
    assert!(!book.get(id).ok_or("missing")?.wire.local_interested);
    let mut bf = bytes::BytesMut::from(&[0, 0, 0, 2, 5, 0x80][..]);
    book.on_event(
        &mut ctrl,
        PeerIoEvent::Read {
            peer: id,
            bytes: bf.split().freeze(),
        },
        opts,
        3,
    )?;
    book.sync_interest(&mut ctrl, id, (&wanted, &have), opts, 4);
    assert!(book.get(id).ok_or("missing")?.wire.local_interested);
    tasks.shutdown().await;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn pending_handshakes_blocks_concurrent_redial_of_blackholed_target() -> TestResult {
    use crate::session::listeners::{HANDSHAKE_TIMEOUT, PendingHandshakes};
    use tokio::time::{Duration, Instant, advance};

    let mut pending = PendingHandshakes::<()>::default();
    let hash = InfoHash([0xab; 20]);
    let other_hash = InfoHash([0xcd; 20]);
    let addr: SocketAddr = "198.51.100.7:6881".parse()?;
    let expires = Instant::now() + HANDSHAKE_TIMEOUT;
    assert!(pending.try_start_outbound((hash, addr), expires, std::future::pending())?);
    assert!(pending.has_outbound(&(hash, addr)));
    for _ in 0..5 {
        advance(Duration::from_secs(5)).await;
        let next_exp = Instant::now() + HANDSHAKE_TIMEOUT;
        assert!(!pending.try_start_outbound((hash, addr), next_exp, std::future::pending())?);
    }
    // A distinct torrent sharing the same seeder IP is still allowed to dial concurrently.
    let other_exp = Instant::now() + HANDSHAKE_TIMEOUT;
    let err_fut = std::future::ready(Err(crate::error::EngineError::Io(std::io::Error::new(
        std::io::ErrorKind::ConnectionRefused,
        "refused",
    ))));
    assert!(pending.try_start_outbound((other_hash, addr), other_exp, err_fut)?);
    let refused = pending.join_next().await.ok_or("missing refusal")??;
    assert!(refused.is_err());
    assert_eq!(pending.take_failed(), vec![((other_hash, addr), false)]);
    let res = pending.join_next().await.ok_or("missing timeout")??;
    assert!(res.is_err());
    assert!(!pending.has_outbound(&(hash, addr)));
    assert_eq!(pending.take_failed(), vec![((hash, addr), true)]);
    pending.shutdown().await;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn pending_handshakes_tracks_ip_and_dedups_same_torrent_ip_across_ports() -> TestResult {
    use crate::session::listeners::{HANDSHAKE_TIMEOUT, PendingHandshakes};
    use tokio::time::Instant;

    let mut pending = PendingHandshakes::<()>::default();
    let hash = InfoHash([0x12; 20]);
    let other_hash = InfoHash([0x34; 20]);
    let addr1: SocketAddr = "198.51.100.10:6881".parse()?;
    let addr2: SocketAddr = "198.51.100.10:51413".parse()?;
    let exp = Instant::now() + HANDSHAKE_TIMEOUT;

    assert!(!pending.has_pending_ip(addr1.ip()));
    assert!(!pending.has_pending_outbound_addr(addr1));
    assert!(pending.try_start_outbound((hash, addr1), exp, std::future::pending())?);
    assert!(pending.has_pending_ip(addr1.ip()));
    assert!(pending.has_pending_outbound_addr(addr1));
    assert!(!pending.has_pending_outbound_addr(addr2));
    // Same torrent + same IP on a different port is rejected by can_start_outbound.
    assert!(!pending.try_start_outbound((hash, addr2), exp, std::future::pending())?);
    // Distinct torrent on the same IP is still permitted.
    assert!(pending.try_start_outbound((other_hash, addr2), exp, std::future::pending())?);
    pending.shutdown().await;
    assert!(!pending.has_pending_ip(addr1.ip()));
    Ok(())
}
