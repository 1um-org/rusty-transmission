//! A mixed failed piece is blamed block by block once a good copy arrives.

use super::{
    A, B, ManualClock, PeerConnectionId, SEED, SessionActor, TestResult, add_tor, batch,
    make_actor, next_task, sample_meta, webseed_actor_with,
};
use crate::session::scripts::CheckedPiece;
use crate::session::timers::{
    PieceSource::{self, Peer},
    block_hashes, record_block,
};
use crate::torrent::TorrentId;
use std::time::{Duration, Instant};
use tr_codec::crypto::sha1_digest;

/// Strikes for bad piece data drained since the last call.
fn piece_strikes(actor: &mut SessionActor) -> u64 {
    let mut t = crate::stats::telemetry::Telemetry::default();
    actor.network.strikes.drain_telemetry(&mut t);
    t.swarm.strikes_by_reason[2]
}

/// Commits a copy of piece 0 whose two blocks came from `from` and hash to `hashes`.
fn attempt(
    actor: &mut SessionActor,
    id: TorrentId,
    from: [PieceSource; 2],
    passed: bool,
    hashes: [u8; 2],
) -> TestResult {
    let torrents = &actor.inbox.state.torrents.torrents;
    let torrent = &torrents.get(&id).ok_or("entry")?.torrent;
    for (block, source) in (0..).zip(from) {
        record_block(&mut actor.work.piece_blame, torrent, block, Some(source));
    }
    actor.commit_piece(CheckedPiece {
        id,
        piece: 0,
        passed,
        files: vec![],
        block_hashes: hashes.map(|h| [h; 20]).to_vec(),
    });
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn good_refetch_strikes_only_the_peer_whose_block_differed() -> TestResult {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "mixed")?;
    let meta = sample_meta(4, 65_536, 32_768);
    let id = add_tor(&mut actor, meta, &tmp.0, None, 10, false)?;
    let (Peer(a), Peer(b)) = (A, B) else {
        return Err("peers".into());
    };
    for round in 1..=3 {
        attempt(&mut actor, id, [A, B], false, [9, 2])?;
        assert_eq!(piece_strikes(&mut actor), 0);
        actor.work.clear_peer_uploads(PeerConnectionId(1));
        attempt(&mut actor, id, [B, B], true, [1, 2])?;
        assert_eq!(piece_strikes(&mut actor), 1);
        assert_eq!(actor.network.strikes.is_banned(a, 0), round == 3);
        assert!(!actor.network.strikes.is_banned(b, 0));
        assert!(actor.work.piece_blame.is_empty());
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn good_refetch_pauses_the_webseed_whose_block_differed() -> TestResult {
    let (mut actor, _tmp, id) = webseed_actor_with(32_768)?;
    let task = next_task(&mut actor, Instant::now()).ok_or("task")?;
    actor.finish_webseed(task, Ok(batch(&[0], 0)));
    actor.work.piece_blame.take(id, 0);
    attempt(&mut actor, id, [SEED, B], false, [9, 2])?;
    attempt(&mut actor, id, [B, B], true, [1, 2])?;
    assert_eq!(piece_strikes(&mut actor), 0);
    assert!(next_task(&mut actor, Instant::now()).is_none());
    // Bad data is severe: the third backoff step, not the first.
    let early = Instant::now() + Duration::from_secs(5);
    assert!(next_task(&mut actor, early).is_none());
    let later = Instant::now() + Duration::from_secs(120);
    assert!(next_task(&mut actor, later).is_some());
    Ok(())
}

struct NoStore;

impl crate::disk::cache::BlockStorage for NoStore {
    fn read_torrent_bytes(
        &mut self,
        _: u64,
        _: u64,
        dst: &mut [u8],
    ) -> Result<(), crate::error::EngineError> {
        dst.fill(7);
        Ok(())
    }
    fn write_torrent_bytes(
        &mut self,
        _: u64,
        _: u64,
        _: &[u8],
    ) -> Result<(), crate::error::EngineError> {
        Ok(())
    }
}

#[test]
fn block_hashes_cover_each_blocks_share_of_the_piece() -> TestResult {
    // Piece 1 is the second half of block 1 and all of block 2.
    let blocks = tr_codec::geometry::BlockInfo::new(49_152, 24_576)?;
    let writes = [(2u32, bytes::Bytes::from(vec![3; 16_384]))];
    let spans = (
        blocks.byte_span_for_piece(1),
        blocks.block_span_for_piece(1),
    );
    let got = block_hashes(blocks, spans, 1, &writes, &mut Vec::new(), &mut NoStore)?;
    assert_eq!(
        got,
        [sha1_digest(&[7; 8192]), sha1_digest(&vec![3; 16_384])]
    );
    Ok(())
}
