//! Piece-level request planning for one peer.

use tr_codec::bitfield::Bitfield;
use tr_codec::geometry::BlockInfo;
use tr_codec::json::Value;

use crate::peer::wire::WireOptions;
use crate::peer::wire::piece_io::PieceIo;
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::session::on_peer::PeerControl;
use crate::torrent::TorrentId;
use crate::torrent::state::TorrentEntry;

use super::actor_dial_pieces::with_plan;
use super::actor_dial_select::{SelectCtx, select_pieces};
use crate::session::actor::{SessionActor, accepts_wire};

/// Default local `reqq` when settings do not configure one.
const DEFAULT_REQQ: usize = 512;
/// Duplicate requests only run once remaining wanted blocks reach this threshold.
const ENDGAME_BLOCKS: usize = 512;

fn is_endgame(entry: &TorrentEntry, wanted: &Bitfield, wanted_blocks: u64) -> bool {
    let t = &entry.torrent;
    if wanted_blocks <= ENDGAME_BLOCKS as u64 {
        return true;
    }
    if wanted.has_all() {
        return (t.blocks.block_count() as usize).saturating_sub(t.completed_blocks.count())
            <= ENDGAME_BLOCKS;
    }
    let (mut left, mut next_block) = (0usize, 0u32);
    for p in 0..t.blocks.piece_count() {
        if !wanted.test(p as usize) {
            continue;
        }
        let bs = t.blocks.block_span_for_piece(p);
        if t.checked_pieces.test(p as usize) {
            next_block = next_block.max(bs.end);
            continue;
        }
        let begin = bs.begin.max(next_block);
        if begin < bs.end {
            let done = t
                .completed_blocks
                .count_range(begin as usize, bs.end as usize);
            left += ((bs.end - begin) as usize).saturating_sub(done);
            next_block = bs.end;
            if left > ENDGAME_BLOCKS {
                return false;
            }
        }
    }
    true
}

fn pick_requests(
    candidates: &[u32],
    take: usize,
    endgame: bool,
    blocks: BlockInfo,
    completed: &Bitfield,
    avail: &Bitfield,
    own_pieces: &PieceIo,
    other_pending: impl Fn(&BlockRequest) -> bool,
) -> (Option<u32>, Vec<BlockRequest>) {
    let (mut last, mut requests) = (None, Vec::with_capacity(take));
    for allow_dup in [false, true] {
        for &p in candidates {
            if requests.len() >= take {
                break;
            }
            let span = blocks.block_span_for_piece(p);
            for b in span.begin..span.end {
                if completed.test(b as usize) {
                    continue;
                }
                for req in own_pieces.requests_for_block(b) {
                    if requests.len() >= take {
                        break;
                    }
                    let dup = !allow_dup && other_pending(&req);
                    if !dup
                        && !own_pieces.is_pending(&req)
                        && avail.test(req.piece as usize)
                        && !requests.contains(&req)
                    {
                        requests.push(req);
                        last = Some(p);
                    }
                }
            }
        }
        if !endgame || requests.len() >= take {
            break;
        }
    }
    (last, requests)
}

impl SessionActor {
    pub(in crate::session::actor) fn refill_peer(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        options: WireOptions,
        now: u64,
    ) {
        let ceiling = self.wire_pool_ceiling();
        let reqq = self
            .inbox
            .config
            .raw_settings
            .get("reqq")
            .and_then(Value::as_u64)
            .map_or(DEFAULT_REQQ, |v| v as usize)
            .max(1);
        let state = &mut self.inbox.state;
        if state.blocks.used_bytes() >= ceiling {
            self.work.pool_throttled = true;
            return;
        }
        let Some(entry) = state
            .torrents
            .torrents
            .get(&torrent)
            .filter(|e| accepts_wire(e))
        else {
            return;
        };
        let network = &mut self.network;
        let Some(active) = network.book.get(peer) else {
            return;
        };
        let target = (2048 / network.peers_by_id.len().max(1))
            .clamp(16, 128)
            .min(active.wire.remote_request_limit)
            .min(reqq);
        let (count, pend) = (entry.torrent.blocks.block_count(), active.pieces.pending());
        if !entry.torrent.has_metadata()
            || active.wire.remote_choking
            || !network.layouts.contains_key(&torrent)
            || count == 0
            || entry.torrent.completed_blocks.count() >= count as usize
            || active.inbound.availability().has_none()
            || pend > target * 3 / 4
        {
            return;
        }
        let take = target.saturating_sub(pend);
        if take == 0 {
            return;
        }
        let blocks = entry.torrent.blocks;
        let pieces = blocks.piece_count().max(1);
        let cursor = network
            .dial
            .cursor
            .entry(peer)
            .or_insert((peer.0 as u32).wrapping_mul(17));
        let start = *cursor % pieces;
        let peer_ids = network.book.torrent_peers(torrent);
        let (avail, checked) = (active.inbound.availability(), &entry.torrent.checked_pieces);
        let book = &network.book;
        let sequential = (entry.resume.sequential_download == Some(true))
            .then(|| entry.resume.sequential_download_from_piece.unwrap_or(0));
        let (candidates, endgame) =
            with_plan(&mut network.dial.want_plans, torrent, entry, |plan| {
                if plan.wanted_blocks == 0 {
                    return (Vec::new(), false);
                }
                let (mut all, mut partial) = (0u32, Vec::new());
                for &id in peer_ids {
                    if let Some(a) = book.get(id).map(|o| o.inbound.availability()) {
                        if a.has_all() {
                            all = all.saturating_add(1);
                        } else if !a.has_none() {
                            partial.push(a);
                        }
                    }
                }
                let ctx = SelectCtx {
                    blocks,
                    avail,
                    wanted: &plan.wanted,
                    tiers: &plan.tiers,
                    checked,
                    completed: &entry.torrent.completed_blocks,
                    start,
                    sequential_from: sequential,
                    limit: take,
                };
                let picked = select_pieces(&ctx, |p| {
                    all + partial.iter().filter(|a| a.test(p)).count() as u32
                });
                (picked, is_endgame(entry, &plan.wanted, plan.wanted_blocks))
            });
        if candidates.is_empty() {
            return;
        }
        let other_pending = |req: &BlockRequest| {
            peer_ids.iter().any(|&id| {
                id != peer
                    && network
                        .book
                        .get(id)
                        .is_some_and(|o| o.pieces.is_pending(req))
            })
        };
        let (last, requests) = pick_requests(
            &candidates,
            take,
            endgame,
            blocks,
            &entry.torrent.completed_blocks,
            avail,
            &active.pieces,
            other_pending,
        );
        if let Some(p) = last {
            *cursor = (p + 1) % pieces;
        }
        let mut control = PeerControl {
            manager: &mut network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        let _ = network
            .book
            .request_downloads(&mut control, peer, &requests, options, now);
        if !self.network.utp_ids.is_empty() {
            self.prune_utp_orphans();
        }
    }
}

#[cfg(test)]
mod tests {
    use tr_codec::InfoHash;
    use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

    use super::*;
    use crate::torrent::Torrent;

    fn dnd_entry() -> Result<TorrentEntry, Box<dyn std::error::Error>> {
        let (ps, count) = (16_384u32, 610u32);
        let file = |i, len| TorrentFile {
            path: format!("f{i}"),
            length: len,
            begin_piece: 0,
            end_piece: 0,
        };
        let meta = TorrentMetainfo {
            info_hash: Some(InfoHash::from_bytes([1; 20])),
            name: "dnd-endgame".into(),
            piece_size: ps,
            piece_count: count,
            pieces: vec![[1; 20]; count as usize],
            total_size: u64::from(count) * u64::from(ps),
            files: vec![file(0, 600 * u64::from(ps)), file(1, 10 * u64::from(ps))],
            ..TorrentMetainfo::default()
        };
        Ok(TorrentEntry::new(
            Torrent::from_metainfo(TorrentId(1), meta)?,
            String::new(),
            None,
            0,
        ))
    }

    #[test]
    fn allow_dup_gates_on_dnd_endgame_and_full_pipeline() -> Result<(), Box<dyn std::error::Error>>
    {
        let (mut entry, mut plans) = (dnd_entry()?, std::collections::BTreeMap::new());
        assert!(!with_plan(&mut plans, TorrentId(1), &entry, |p| {
            is_endgame(&entry, &p.wanted, p.wanted_blocks)
        }));
        entry.resume.dnd = vec![true, false];
        entry.flags.bump_dnd();
        assert!(with_plan(&mut plans, TorrentId(1), &entry, |p| {
            is_endgame(&entry, &p.wanted, p.wanted_blocks)
        }));

        let blocks = entry.torrent.blocks;
        let mut avail = Bitfield::new(blocks.piece_count() as usize);
        avail.set_has_all();
        let (completed, own, cands) = (
            &entry.torrent.completed_blocks,
            PieceIo::new(blocks),
            [600, 601, 602, 603],
        );
        let (_, reqs) = pick_requests(&cands, 4, false, blocks, completed, &avail, &own, |_| true);
        assert!(reqs.is_empty());

        let (_, full) = pick_requests(&cands, 2, true, blocks, completed, &avail, &own, |r| {
            r.piece >= 602
        });
        assert_eq!(
            full.iter().map(|r| r.piece).collect::<Vec<_>>(),
            vec![600, 601]
        );

        let (_, dup) = pick_requests(&cands, 4, true, blocks, completed, &avail, &own, |r| {
            r.piece >= 602
        });
        assert_eq!(
            dup.iter().map(|r| r.piece).collect::<Vec<_>>(),
            vec![600, 601, 602, 603]
        );
        Ok(())
    }
}
