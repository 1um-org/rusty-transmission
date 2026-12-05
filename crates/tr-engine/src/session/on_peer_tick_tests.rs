use super::*;
use crate::peer::{handshake::*, io::PeerTransport, *};
use crate::spawner::ReactorTasks;
use crate::torrent::{Torrent, TorrentState, state::TorrentEntry};
use crate::{bandwidth::BandwidthTree, disk::cache::BlockPool, net::FamilyPolicy};
use bytes::{Bytes, BytesMut};
use tokio::net::{TcpListener, TcpStream};
use tr_codec::{InfoHash, PeerId};

type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;
struct Ctx(PeerManager, BandwidthTree, BlockPool);

fn ctrl(c: &mut Ctx) -> PeerControl<'_> {
    PeerControl {
        manager: &mut c.0,
        bandwidth: &mut c.1,
        pool: &mut c.2,
    }
}

type Rig = (PeerBook, PeerConnectionId, Ctx, ReactorTasks<()>);

async fn setup(peer_id: [u8; 20]) -> Res<Rig> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let remote = listener.local_addr()?;
    let (stream, _a) = tokio::try_join!(TcpStream::connect(remote), listener.accept())?;
    let peer = PeerAddr::new(remote)?;
    let tp = PeerTransport::tcp(stream, peer, FamilyPolicy::V4Only)?;
    let (tid, hash, peer_id) = (TorrentId(1), InfoHash([1; 20]), PeerId(peer_id));
    let mut entry = TorrentEntry::new(Torrent::from_magnet(tid, hash), String::new(), None, 0);
    entry.torrent.state = TorrentState::Running;
    let torrent = HandshakeTorrent {
        torrent: tid,
        info_hash: hash,
        peer_id,
        private: false,
    };
    let hs = HandshakeOutcome {
        torrent,
        peer,
        peer_id,
        flags: Default::default(),
        transport: TransportKind::Tcp,
        direction: PeerDirection::Outbound,
        crypto: HandshakeCrypto::Plaintext,
        buffered: Default::default(),
    };
    let mut ctx = Ctx(
        PeerManager::new(200, FamilyPolicy::V4Only),
        BandwidthTree::default(),
        BlockPool::new(),
    );
    let (mut tasks, mut book) = (ReactorTasks::default(), PeerBook::default());
    let (bl, (tx, _rx)) = (Default::default(), peer_io_event_channel());
    let id = book.attach(&mut ctrl(&mut ctx), &entry, hs, tp, &bl, (&mut tasks, tx))?;
    Ok((book, id, ctx, tasks))
}

#[tokio::test]
async fn seed_to_seed_requires_local_done_and_upload_only() -> Res {
    let (mut book, id, _ctx, mut tasks) = setup([2; 20]).await?;
    assert!(book.seed_to_seed_peers(|_| true).is_empty());
    let a = book.peers.get_mut(&id).ok_or("peer missing")?;
    let mut buf = BytesMut::from(&[0, 0, 0, 2, 5, 0xFF][..]);
    a.inbound
        .receive(&mut a.wire, &mut buf, Default::default(), 1)?;
    assert_eq!(book.seed_to_seed_peers(|_| true), vec![id]);
    assert!(book.seed_to_seed_peers(|_| false).is_empty());
    tasks.shutdown().await;
    Ok(())
}

#[tokio::test]
async fn choke_dnd_stats_and_active_torrents() -> Res {
    let (mut book, id, mut ctx, mut tasks) = setup(*b"-TR4140-000000000000").await?;
    let (mut ctrl, opts) = (ctrl(&mut ctx), WireOptions::default());
    assert_eq!(
        book.active_torrents().collect::<Vec<_>>(),
        vec![TorrentId(1)]
    );
    assert_eq!(
        book.get(id).ok_or("missing")?.client_name,
        "Transmission 4.1.4"
    );
    book.on_event(
        &mut ctrl,
        PeerIoEvent::Written {
            peer: id,
            bytes: 50,
            upload_credit: 0,
            piece_bytes: 0,
        },
        opts,
        1,
    )?;
    book.on_event(
        &mut ctrl,
        PeerIoEvent::Read {
            peer: id,
            bytes: Bytes::from_static(&[0; 4]),
        },
        opts,
        2,
    )?;
    let active = book.peers.get_mut(&id).ok_or("missing")?;
    assert_eq!((active.bytes_to_peer, active.bytes_to_client), (50, 4));
    let mut bf = BytesMut::from(&[0, 0, 0, 2, 5, 0x40][..]);
    active.inbound.receive(&mut active.wire, &mut bf, opts, 2)?;
    let (mut wanted, have) = (Bitfield::new(8), Bitfield::new(8));
    for (bit, now, exp) in [(0, 3, false), (1, 4, true)] {
        wanted.set(bit, true);
        book.sync_dnd(&mut ctrl, TorrentId(1), (&wanted, &have), opts, now);
        assert_eq!(book.get(id).ok_or("missing")?.wire.local_interested, exp);
    }
    book.set_choke(&mut ctrl, id, false, opts, 5);
    if let Some(mb) = book.mailbox(id) {
        while mb.try_send(PeerIoCommand::ReadAllowance(0)).is_ok() {}
    }
    book.set_choke(&mut ctrl, id, true, opts, 6);
    assert!(book.get(id).ok_or("missing")?.wire.local_choking);
    assert!(book.disconnect(&mut ctrl, id) && book.active_torrents().next().is_none());
    tasks.shutdown().await;
    Ok(())
}
