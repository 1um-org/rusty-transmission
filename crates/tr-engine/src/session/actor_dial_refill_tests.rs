//! Unit and reactor tests for adaptive peer request refill and 2-copy endgame caps.

use std::collections::{BTreeMap, BTreeSet};

use bytes::Bytes;
use tokio::net::{TcpListener, TcpStream};
use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};
use tr_codec::wire::{bt_msg::BtMsg, bt_msg::encode, handshake_frame::BtHandshakeFlags};
use tr_codec::{InfoHash, PeerId};

use super::*;
use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
use crate::peer::wire::piece_io::REQUEST_TIMEOUT;
use crate::peer::{PeerAddr, PeerDirection, PeerIoEvent, TransportKind, io::PeerTransport};
use crate::session::actor::actor_verify::post::memleak_tests::{Tmp, make_actor};
use crate::torrent::{Torrent, lifecycle::AddTorrentParams, state::TorrentEntry};
use crate::{net::FamilyPolicy, seams::ManualClock, stats::telemetry::Telemetry};

type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn pend(a: &SessionActor, p: PeerConnectionId) -> usize {
    a.network.book.get(p).map_or(0, |x| x.pieces.pending())
}
fn send_raw(a: &mut SessionActor, peer: PeerConnectionId, f: Vec<u8>) -> Res {
    let bytes = Bytes::from(f);
    Ok(a.on_peer_batch(PeerIoEvent::Read { peer, bytes })?)
}
fn piece_bytes(index: u32, offset: u32, fill: u8, out: &mut Vec<u8>) -> Res {
    let block = &[fill; 16_384];
    Ok(encode(
        &BtMsg::Piece {
            index,
            offset,
            block,
        },
        out,
    )?)
}
fn tfile(path: &str, length: u64, begin_piece: u32, end_piece: u32) -> TorrentFile {
    let path = path.into();
    TorrentFile {
        path,
        length,
        begin_piece,
        end_piece,
        is_pad: false,
    }
}
fn build_meta(tag: u8, ps: u32, count: u32, files: Vec<TorrentFile>) -> TorrentMetainfo {
    TorrentMetainfo {
        info_hash: Some(InfoHash::from_bytes([tag; 20])),
        name: "t.bin".into(),
        piece_size: ps,
        piece_count: count,
        pieces: vec![[tag; 20]; count as usize],
        total_size: u64::from(count) * u64::from(ps),
        files,
        ..Default::default()
    }
}
async fn close_actor(mut actor: SessionActor, peers: &[PeerConnectionId]) {
    peers.iter().for_each(|&p| actor.disconnect(p));
    tokio::join!(actor.work.tasks.shutdown(), actor.network.tasks.shutdown());
}
fn dnd_entry() -> Res<TorrentEntry> {
    let u = 16_384u64;
    let files = vec![tfile("f0", 600 * u, 0, 600), tfile("f1", 10 * u, 600, 610)];
    let tor = Torrent::from_metainfo(TorrentId(1), build_meta(1, 16_384, 610, files))?;
    Ok(TorrentEntry::new(tor, String::new(), None, 0))
}

async fn make_refill_actor(n: u32) -> Res<(SessionActor, TorrentId, Tmp)> {
    let (mut actor, tmp) = make_actor(&ManualClock::new(1_000_000), "refill-stall")?;
    let f = vec![tfile("s.bin", u64::from(n) * 32_768, 0, n)];
    let meta = build_meta(9, 32_768, n, f);
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let tid = actor.inbox.state.torrents.add(AddTorrentParams {
        info_hash: InfoHash::from_bytes([9; 20]),
        metainfo: Some(meta),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(false),
        download_dir: dl,
        incomplete_dir: None,
        now_unix: 1_000,
        has_local_data_override: Some(false),
    })?;
    actor.prepare_layout(tid);
    let done = actor.work.completed.recv().await.ok_or("layout missing")?;
    actor.on_completion(done).await;
    Ok((actor, tid, tmp))
}

async fn attach_seed(a: &mut SessionActor, tid: TorrentId, tag: u8) -> Res<PeerConnectionId> {
    let ln = TcpListener::bind("127.0.0.1:0").await?;
    let addr = ln.local_addr()?;
    let (cli, _) = tokio::try_join!(TcpStream::connect(addr), ln.accept())?;
    let peer = PeerAddr::new(addr)?;
    let tp = PeerTransport::tcp(cli, peer, FamilyPolicy::V4Only)?;
    let (info_hash, peer_id, private) = (InfoHash::from_bytes([9; 20]), PeerId([1; 20]), false);
    let flags = BtHandshakeFlags {
        fext: true,
        ..Default::default()
    };
    let hs = HandshakeOutcome {
        torrent: HandshakeTorrent {
            torrent: tid,
            info_hash,
            peer_id,
            private,
        },
        peer,
        peer_id: PeerId([tag; 20]),
        flags,
        transport: TransportKind::Tcp,
        direction: PeerDirection::Outbound,
        crypto: HandshakeCrypto::Plaintext,
        buffered: Bytes::new(),
    };
    let (st, net) = (&mut a.inbox.state, &mut a.network);
    let entry = st.torrents.torrents.get(&tid).ok_or("missing")?;
    let mut ctrl = PeerControl {
        manager: &mut net.manager,
        bandwidth: &mut st.bandwidth,
        pool: &mut st.blocks,
    };
    let tasks = (&mut net.tasks, net.peer_tx.clone());
    let pid = net
        .book
        .attach(&mut ctrl, entry, hs, tp, &st.blocklist, tasks)?;
    net.peers_by_id.insert(pid, tid);
    let mut init = Vec::new();
    encode(&BtMsg::FextHaveAll, &mut init)?;
    encode(&BtMsg::Unchoke, &mut init)?;
    send_raw(a, pid, init)?;
    Ok(pid)
}

#[test]
fn allow_dup_gates_on_dnd_endgame_and_full_pipeline() -> Res {
    let (mut entry, mut plans) = (dnd_entry()?, BTreeMap::new());
    assert!(!with_plan(&mut plans, TorrentId(1), &entry, |w| w.is_endgame()));
    entry.resume.dnd = vec![true, false];
    entry.flags.bump_dnd();
    assert!(with_plan(&mut plans, TorrentId(1), &entry, |w| w.is_endgame()));
    let blocks = entry.torrent.blocks;
    let mut avail = Bitfield::new(blocks.piece_count() as usize);
    avail.set_has_all();
    let (own, cands) = (PieceIo::new(blocks), [600, 601, 602, 603]);
    let src = PickSource {
        blocks,
        completed: &entry.torrent.completed_blocks,
        avail: &avail,
        own_pieces: &own,
    };
    let pick = |n, end, f: fn(&BlockRequest) -> (usize, u64)| -> Vec<u32> {
        let (_, r) = pick_requests(&cands, n, end, &src, f);
        r.into_iter().map(|x| x.piece).collect()
    };
    assert!(pick(4, false, |_| (1, 0)).is_empty());
    let hi: fn(&BlockRequest) -> (usize, u64) = |r| (usize::from(r.piece >= 602), 0);
    let slow: fn(&BlockRequest) -> (usize, u64) = |r| (1, if r.piece >= 602 { 8_000 } else { 25 });
    assert_eq!(pick(2, true, hi), vec![600, 601]);
    assert_eq!(pick(4, true, hi), vec![600, 601, 602, 603]);
    assert_eq!(pick(2, true, slow), vec![602, 603]);
    Ok(())
}

#[test]
fn completed_unchecked_pieces_are_skipped_by_select_uniform() -> Res {
    let blocks = BlockInfo::new(16 * 32_768, 32_768)?;
    let (mut avail, mut wanted, checked) =
        (Bitfield::new(16), Bitfield::new(16), Bitfield::new(16));
    avail.set_has_all();
    wanted.set_has_all();
    let mut completed = Bitfield::new(blocks.block_count() as usize);
    (0..8).for_each(|b| completed.set(b, true));
    let (tiers, partial) = (vec![1u8; 16], BTreeSet::new());
    let ctx = SelectCtx {
        blocks,
        avail: &avail,
        wanted: &wanted,
        tiers: &tiers,
        checked: &checked,
        completed: &completed,
        partial: Some(&partial),
        uniform_tier: true,
        uniform_rarity: true,
        start: 0,
        sequential_from: None,
        limit: 4,
    };
    assert_eq!(select_pieces(&ctx, |_| 2), vec![4, 5, 6, 7]);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn tick_peers_and_keepalive_refill_idle_unchoked_peer() -> Res {
    let (mut actor, tid, _tmp) = make_refill_actor(4).await?;
    let pid = attach_seed(&mut actor, tid, 2).await?;
    assert!(pend(&actor, pid) > 0);
    let opts = actor.wire_options();
    actor.tick_peers(opts, 100);
    actor.tick_peers(opts, 100 + REQUEST_TIMEOUT.as_millis() as u64 + 10);
    assert!(pend(&actor, pid) > 0);
    close_actor(actor, &[pid]).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn review_silent_peer() -> Res {
    let (mut actor, tid, _tmp) = make_refill_actor(1024).await?;
    let p_silent = attach_seed(&mut actor, tid, 2).await?;
    let opts = actor.wire_options();
    actor.tick_peers(opts, 100);
    let initial = pend(&actor, p_silent);
    assert!((4..=8).contains(&initial), "unproven burst={initial}");
    actor.tick_peers(opts, 25_200);
    let refilled = pend(&actor, p_silent);
    assert!((1..=2).contains(&refilled) && refilled < initial);
    let mut tel = Telemetry::default();
    actor.network.manager.drain_telemetry(&mut tel);
    assert_eq!(tel.swarm.block_requests_timed_out as usize, initial);
    let p_fast = attach_seed(&mut actor, tid, 3).await?;
    assert!((4..=8).contains(&pend(&actor, p_fast)));
    for _ in 0..3 {
        let mut frames = Vec::new();
        let reqs: Vec<_> = actor
            .network
            .book
            .get(p_fast)
            .into_iter()
            .flat_map(|a| {
                (0..2048u32)
                    .flat_map(|b| a.pieces.requests_for_block(b))
                    .filter(|r| a.pieces.is_pending(r))
            })
            .collect();
        for r in reqs {
            piece_bytes(r.piece, r.offset, 7, &mut frames)?;
        }
        send_raw(&mut actor, p_fast, frames)?;
    }
    assert!(pend(&actor, p_fast) > 16);
    actor.tick_peers(opts, 26_000);
    actor.tick_peers(opts, 30_000);
    assert!(pend(&actor, p_fast) > 0);
    actor.tick_peers(opts, 50_300);
    assert_eq!(pend(&actor, p_silent), 0);
    actor.tick_peers(opts, 54_400);
    assert!((1..=2).contains(&pend(&actor, p_silent)));
    close_actor(actor, &[p_silent, p_fast]).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn review_last_request() -> Res {
    let blocks = BlockInfo::new(16_384, 16_384)?;
    let (completed, mut avail, own) = (Bitfield::new(1), Bitfield::new(1), PieceIo::new(blocks));
    avail.set_has_all();
    let src = PickSource {
        blocks,
        completed: &completed,
        avail: &avail,
        own_pieces: &own,
    };
    let mut selected = 0usize;
    for _ in 0..24 {
        let (_, norm) = pick_requests(&[0], 85, false, &src, |_| (selected, 0));
        assert_eq!(norm.len(), usize::from(selected == 0));
        let (_, endg) = pick_requests(&[0], 85, true, &src, |_| (selected, 0));
        selected += endg.len();
    }
    assert_eq!(selected, 2);
    let (mut actor, tid, _tmp) = make_refill_actor(4).await?;
    let [p1, p2, p3, p4] = [
        attach_seed(&mut actor, tid, 10).await?,
        attach_seed(&mut actor, tid, 11).await?,
        attach_seed(&mut actor, tid, 12).await?,
        attach_seed(&mut actor, tid, 13).await?,
    ];
    let peers = [p1, p2, p3, p4];
    assert_eq!(
        (
            peers.iter().map(|&p| pend(&actor, p)).sum::<usize>(),
            pend(&actor, p4)
        ),
        (16, 0)
    );
    let mut f = Vec::new();
    piece_bytes(0, 0, 3, &mut f)?;
    send_raw(&mut actor, p1, f.clone())?;
    send_raw(&mut actor, p2, f)?;
    let mut tel = Telemetry::default();
    actor.network.manager.drain_telemetry(&mut tel);
    assert!(tel.swarm.block_requests_cancelled >= 1 && tel.swarm.dup_block_bytes == 16_384);
    close_actor(actor, &peers).await;
    Ok(())
}
