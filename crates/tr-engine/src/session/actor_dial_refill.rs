//! Piece-level request planning for one peer.

use tr_codec::json::Value;

use crate::peer::PeerConnectionId;
use crate::peer::wire::WireOptions;
use crate::session::on_peer::PeerControl;
use crate::torrent::TorrentId;

use super::actor_dial_pieces::with_plan;
use super::actor_dial_select::{SelectCtx, select_pieces};
use crate::session::actor::{SessionActor, accepts_wire};

/// Default local `reqq` when settings do not configure one.
const DEFAULT_REQQ: usize = 512;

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
        let torrents = &state.torrents.torrents;
        let Some(entry) = torrents.get(&torrent).filter(|e| accepts_wire(e)) else {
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
        let c0 = (peer.0 as u32).wrapping_mul(17);
        let cursor = network.dial.cursor.entry(peer).or_insert(c0);
        let start = *cursor % pieces;
        let peer_ids = network.book.torrent_peers(torrent);
        let (avail, checked) = (active.inbound.availability(), &entry.torrent.checked_pieces);
        let book = &network.book;
        let sequential = (entry.resume.sequential_download == Some(true))
            .then(|| entry.resume.sequential_download_from_piece.unwrap_or(0));
        let candidates = with_plan(&mut network.dial.want_plans, torrent, entry, |plan| {
            if plan.wanted_blocks == 0 {
                return Vec::new();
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
            select_pieces(&ctx, |p| {
                peer_ids
                    .iter()
                    .filter(|&&id| {
                        book.get(id)
                            .is_some_and(|o| o.inbound.availability().test(p))
                    })
                    .count() as u32
            })
        });
        if candidates.is_empty() {
            if pieces > 4096 {
                *cursor = cursor.wrapping_add(4096) % pieces;
            }
            return;
        }
        let (mut last, mut requests) = (None, Vec::with_capacity(take));
        for allow_dup in [false, true] {
            for &p in &candidates {
                if requests.len() >= take {
                    break;
                }
                let span = blocks.block_span_for_piece(p);
                for b in span.begin..span.end {
                    if entry.torrent.completed_blocks.test(b as usize) {
                        continue;
                    }
                    for req in active.pieces.requests_for_block(b) {
                        if requests.len() >= take {
                            break;
                        }
                        let dup = !allow_dup
                            && peer_ids.iter().any(|&id| {
                                id != peer
                                    && network
                                        .book
                                        .get(id)
                                        .is_some_and(|o| o.pieces.is_pending(&req))
                            });
                        if !dup
                            && !active.pieces.is_pending(&req)
                            && avail.test(req.piece as usize)
                            && !requests.contains(&req)
                        {
                            requests.push(req);
                            last = Some(p);
                        }
                    }
                }
            }
            if !requests.is_empty() {
                break;
            }
        }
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
