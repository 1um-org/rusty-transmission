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

struct PickSource<'a> {
    blocks: BlockInfo,
    completed: &'a Bitfield,
    avail: &'a Bitfield,
    own_pieces: &'a PieceIo,
}

fn pick_requests(
    candidates: &[u32],
    take: usize,
    endgame: bool,
    src: &PickSource<'_>,
    other_pending: impl Fn(&BlockRequest) -> bool,
) -> (Option<u32>, Vec<BlockRequest>) {
    let (mut last, mut requests) = (None, Vec::with_capacity(take));
    for allow_dup in [false, true] {
        for &p in candidates {
            if requests.len() >= take {
                break;
            }
            let span = src.blocks.block_span_for_piece(p);
            for b in span.begin..span.end {
                if src.completed.test(b as usize) {
                    continue;
                }
                for req in src.own_pieces.requests_for_block(b) {
                    if requests.len() >= take {
                        break;
                    }
                    let dup = !allow_dup && other_pending(&req);
                    if !dup
                        && !src.own_pieces.is_pending(&req)
                        && src.avail.test(req.piece as usize)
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
        let raw_reqq = self
            .inbox
            .config
            .raw_settings
            .get("reqq")
            .and_then(Value::as_u64);
        let reqq = raw_reqq.map_or(DEFAULT_REQQ, |v| v as usize).max(1);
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
            || pend > target / 2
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
                    partial: Some(&plan.partial),
                    uniform_tier: plan.uniform_tier,
                    uniform_rarity: partial.is_empty(),
                    start,
                    sequential_from: sequential,
                    limit: take.max(4),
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
        let src = PickSource {
            blocks,
            completed: &entry.torrent.completed_blocks,
            avail,
            own_pieces: &active.pieces,
        };
        let (last, requests) = pick_requests(&candidates, take, endgame, &src, other_pending);
        if let Some(p) = last {
            *cursor = p % pieces;
        } else if let Some(&tail) = candidates.last()
            && candidates.len() >= take.clamp(4, super::actor_dial_select::MAX_CANDIDATES)
        {
            *cursor = (tail + 1) % pieces;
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

    /// Re-primes unchoked peers sitting at zero pending requests on an incomplete torrent.
    pub(in crate::session::actor) fn refill_stalled_torrent_peers(
        &mut self,
        id: TorrentId,
        options: WireOptions,
        now: u64,
    ) {
        let needs = self
            .inbox
            .state
            .torrents
            .torrents
            .get(&id)
            .is_some_and(|e| {
                accepts_wire(e)
                    && e.torrent.has_metadata()
                    && e.torrent.completed_blocks.count() < e.torrent.blocks.block_count() as usize
            });
        if !needs {
            return;
        }
        let book = &self.network.book;
        let idle: Vec<_> = book
            .torrent_peers(id)
            .iter()
            .copied()
            .filter(|&p| {
                book.get(p).is_some_and(|a| {
                    !a.wire.remote_choking
                        && a.pieces.pending() == 0
                        && !a.inbound.availability().has_none()
                })
            })
            .collect();
        for peer in idle {
            self.refill_peer(peer, id, options, now);
        }
    }
}

#[cfg(test)]
#[path = "actor_dial_refill_tests.rs"]
mod tests;
