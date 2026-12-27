//! Piece-level request planning for one peer.

use std::collections::BTreeSet;

use tr_codec::bitfield::Bitfield;
use tr_codec::geometry::BlockInfo;
use tr_codec::json::Value;

use crate::peer::wire::WireOptions;
use crate::peer::wire::piece_io::PieceIo;
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::session::on_peer::PeerControl;
use crate::torrent::TorrentId;

use super::actor_dial_pieces::{ENDGAME_MAX_COPIES, with_plan};
use super::actor_dial_select::{MAX_CANDIDATES, SelectCtx, select_pieces};
use crate::session::actor::{SessionActor, accepts_wire};

/// Default local `reqq` when settings do not configure one.
const DEFAULT_REQQ: usize = 512;

struct PickSource<'a> {
    blocks: BlockInfo,
    completed: &'a Bitfield,
    avail: &'a Bitfield,
    own_pieces: &'a PieceIo,
}

/// Picks up to `take` unrequested blocks first; in endgame (`<= 512` left), fills remaining
/// budget from blocks with `< 2` pending copies, preferring the oldest/slowest in-flight request.
fn pick_requests(
    candidates: &[u32],
    take: usize,
    endgame: bool,
    src: &PickSource<'_>,
    other_pending: impl Fn(&BlockRequest) -> (usize, u64),
) -> (Option<u32>, Vec<BlockRequest>) {
    let (mut last, mut requests, mut dups) = (None, Vec::with_capacity(take), Vec::new());
    // A block straddling two pieces shows up in both spans; visit it once.
    let mut shared = BTreeSet::new();
    for &p in candidates {
        if requests.len() >= take {
            break;
        }
        let span = src.blocks.block_span_for_piece(p);
        for b in span.begin..span.end {
            let straddles = src.blocks.block_loc(b).piece != src.blocks.block_last_loc(b).piece;
            if src.completed.test(b as usize) || (straddles && !shared.insert(b)) {
                continue;
            }
            for req in src.own_pieces.requests_for_block(b) {
                if requests.len() >= take {
                    break;
                }
                if src.own_pieces.is_pending(&req) || !src.avail.test(req.piece as usize) {
                    continue;
                }
                let (copies, age_ms) = other_pending(&req);
                if copies == 0 {
                    requests.push(req);
                    last = Some(p);
                } else if endgame && copies < ENDGAME_MAX_COPIES {
                    dups.push((age_ms, dups.len(), p, req));
                }
            }
        }
    }
    if endgame && requests.len() < take && !dups.is_empty() {
        dups.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        for (_, _, p, req) in dups.into_iter().take(take - requests.len()) {
            requests.push(req);
            last = Some(p);
        }
    }
    (last, requests)
}

impl SessionActor {
    #[expect(
        clippy::too_many_lines,
        reason = "peer refill keeps ordered selection and request accounting together"
    )]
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
            self.set_pool_throttled(true);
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
        let swarm_ceiling = (2048 / network.peers_by_id.len().max(1)).clamp(16, 128);
        let Some(active) = network.book.get(peer) else {
            return;
        };
        let limit = swarm_ceiling
            .min(active.wire.remote_request_limit)
            .min(reqq);
        let target = if active.pieces.is_backed_off(now) {
            if network.book.has_other_pending(torrent, peer) {
                0
            } else {
                active.pieces.probe_window().min(limit)
            }
        } else {
            active
                .pieces
                .target_window(network.book.rates(peer, now).0, now, limit)
        };
        let (count, pend) = (entry.torrent.blocks.block_count(), active.pieces.pending());
        if target == 0
            || (active.pieces.is_backed_off(now) && pend > 0)
            || !entry.torrent.has_metadata()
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
                let endgame = plan.is_endgame();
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
                    limit: if endgame { MAX_CANDIDATES } else { take.max(4) },
                };
                let picked = select_pieces(&ctx, |p| {
                    all + partial.iter().filter(|a| a.test(p)).count() as u32
                });
                (picked, endgame)
            });
        if candidates.is_empty() {
            return;
        }
        let other_pending = |req: &BlockRequest| {
            let (mut copies, mut oldest_age) = (0usize, 0u64);
            for &id in peer_ids {
                if id != peer
                    && let Some(age) = network
                        .book
                        .get(id)
                        .and_then(|o| o.pieces.pending_age_ms(req, now))
                {
                    copies += 1;
                    oldest_age = oldest_age.max(age);
                    if !endgame || copies >= ENDGAME_MAX_COPIES {
                        break;
                    }
                }
            }
            (copies, oldest_age)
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
            && candidates.len() >= take.clamp(4, MAX_CANDIDATES)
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
        let (mut ready, mut backed_off) = (Vec::new(), Vec::new());
        for &p in book.torrent_peers(id) {
            if let Some(a) = book.get(p).filter(|a| {
                !a.wire.remote_choking
                    && a.pieces.pending() == 0
                    && !a.inbound.availability().has_none()
            }) {
                if a.pieces.is_backed_off(now) {
                    backed_off.push(p);
                } else {
                    ready.push(p);
                }
            }
        }
        for peer in ready.into_iter().chain(backed_off) {
            self.refill_peer(peer, id, options, now);
        }
    }
}

#[cfg(test)]
#[path = "actor_dial_refill_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "actor_dial_pick_tests.rs"]
mod pick_tests;
