//! Piece-level request planning for one peer.

use crate::peer::PeerConnectionId;
use crate::peer::wire::WireOptions;
use crate::session::on_peer::PeerControl;
use crate::torrent::TorrentId;

use super::wanted_pieces;
use crate::session::actor::{SessionActor, accepts_wire};

impl SessionActor {
    pub(in crate::session::actor) fn refill_peer(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        options: WireOptions,
        now: u64,
    ) {
        let state = &mut self.inbox.state;
        if state.blocks.used_bytes() >= crate::session::actor::actor_transfer::WIRE_POOL_CEILING {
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
        let target = (1024 / network.peers_by_id.len().max(1)).clamp(6, 16);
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
        let take = active
            .wire
            .remote_request_limit
            .min(target)
            .saturating_sub(pend);
        if take == 0 {
            return;
        }
        let wanted = wanted_pieces(entry);
        let (blocks, pieces) = (
            entry.torrent.blocks,
            entry.torrent.blocks.piece_count().max(1),
        );
        let c0 = (peer.0 as u32).wrapping_mul(17);
        let cursor = network.dial.cursor.entry(peer).or_insert(c0);
        let start = *cursor % pieces;
        let peer_ids = network.book.torrent_peers(torrent);
        let (avail, checked) = (active.inbound.availability(), &entry.torrent.checked_pieces);
        let (mut last, mut requests) = (None, Vec::with_capacity(take));
        for allow_dup in [false, true] {
            for n in 0..pieces {
                if requests.len() >= take {
                    break;
                }
                let p = start.wrapping_add(n) % pieces;
                let pu = p as usize;
                if !avail.test(pu) || !wanted.test(pu) || checked.test(pu) {
                    continue;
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
                        let rp = req.piece as usize;
                        if !dup
                            && !active.pieces.is_pending(&req)
                            && avail.test(rp)
                            && wanted.test(rp)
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
