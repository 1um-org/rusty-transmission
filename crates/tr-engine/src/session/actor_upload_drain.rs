#![forbid(unsafe_code)]

//! Upload queue draining: cached blocks are served on the reactor, the rest become disk reads.

use super::{UPLOAD_BATCH_SIZE, UploadReadItem};
use crate::peer::{BlockRequest, PeerConnectionId, wire::outbound::PEER_UPLOAD_CAP};
use crate::session::actor::SessionActor;
use crate::session::actor::actor_work::UploadWorker;
use crate::session::{on_io::ReadyLayout, timers::accepts_wire};
use crate::torrent::TorrentId;
use bytes::Bytes;
use std::collections::BTreeMap;

/// Cached blocks one pump may serve (512 KiB) before it yields to the reactor.
pub(super) const MAX_CACHE_HITS_PER_PUMP: usize = 32;

impl SessionActor {
    pub(super) fn drain_upload_batch(
        &mut self,
        worker: &UploadWorker,
        deferred: &mut Vec<(PeerConnectionId, TorrentId, BlockRequest)>,
        credit_capped: &mut bool,
        hits_left: &mut usize,
    ) -> (Vec<UploadReadItem>, BTreeMap<TorrentId, (u64, ReadyLayout)>) {
        let mut batch = Vec::with_capacity(UPLOAD_BATCH_SIZE);
        let mut layouts = BTreeMap::new();
        let mut total: usize = self.work.upload_inflight.values().sum();
        let mut credit_avail = self.network.book.upload_credit_available();
        while batch.len() < UPLOAD_BATCH_SIZE {
            let avail = credit_avail.saturating_sub(total);
            if avail < 14 {
                if !self.work.upload_queue.is_empty() {
                    *credit_capped = true;
                }
                break;
            }
            let Some((peer, torrent, req)) = self.work.pop_upload() else {
                break;
            };
            let book = &self.network.book;
            let active = self.network.peers_by_id.get(&peer) == Some(&torrent)
                && book.get(peer).is_some_and(|a| a.uploads.contains(&req));
            if !active {
                continue;
            }
            let frame_len = 13 + req.length as usize;
            let inflight = self.work.upload_inflight.get(&peer).copied().unwrap_or(0);
            let peer_used = book.peer_upload_backlog(peer).saturating_add(inflight);
            if peer_used.saturating_add(frame_len) > PEER_UPLOAD_CAP || avail < frame_len {
                if avail < frame_len {
                    *credit_capped = true;
                }
                deferred.push((peer, torrent, req));
                continue;
            }
            let t = &self.inbox.state.torrents.torrents;
            let Some(entry) = t.get(&torrent).filter(|e| accepts_wire(e)) else {
                continue;
            };
            let offset =
                entry.torrent.blocks.byte_span_for_piece(req.piece).begin + u64::from(req.offset);
            let bytes = entry
                .torrent
                .checked_pieces
                .test(req.piece as usize)
                .then(|| {
                    let cache = &self.inbox.state.cache;
                    (!cache.is_empty() && cache.has_torrent_blocks(torrent.0))
                        .then(|| cache.get_slice(torrent.0, offset, req.length as usize))
                        .flatten()
                })
                .flatten();
            if let Some(bytes) = bytes {
                if *hits_left == 0 {
                    self.work.push_upload_front((peer, torrent, req));
                    break;
                }
                *hits_left -= 1;
                if self.serve_cached_upload(peer, req, bytes) {
                    // Still refused by the peer's queue: retry on a later pump, not in this one.
                    deferred.extend(self.work.pop_upload());
                }
                credit_avail = self.network.book.upload_credit_available();
                continue;
            }
            let Some(layout_gen) = self.ensure_layout_gen(torrent) else {
                deferred.push((peer, torrent, req));
                continue;
            };
            let cached = worker.layouts.lookup(torrent.0, layout_gen).is_some();
            if !cached
                && !layouts.contains_key(&torrent)
                && let Some(layout) = self.network.layouts.get(&torrent).cloned()
            {
                layouts.insert(torrent, (layout_gen, layout));
            }
            *self.work.upload_inflight.entry(peer).or_default() += frame_len;
            total = total.saturating_add(frame_len);
            batch.push((peer, torrent, req, frame_len, offset, layout_gen));
        }
        (batch, layouts)
    }

    /// Sends one cached block; returns `true` when the request went back to the queue front.
    fn serve_cached_upload(
        &mut self,
        peer: PeerConnectionId,
        req: BlockRequest,
        bytes: Bytes,
    ) -> bool {
        // `finish_upload_counted` releases this charge, as it does for a disk read.
        *self.work.upload_inflight.entry(peer).or_default() += 13 + req.length as usize;
        self.finish_upload_counted(peer, req, Ok(bytes), true);
        let held = self.upload_held(peer, &req);
        if !held {
            self.inbox.state.cache.note_upload_lookup(true);
        }
        held
    }

    /// The peer still waits for `req`, so it will be looked up (and counted) again.
    pub(super) fn upload_held(&self, peer: PeerConnectionId, req: &BlockRequest) -> bool {
        let peer = self.network.book.get(peer);
        peer.is_some_and(|p| p.uploads.contains(req))
    }
}

#[cfg(test)]
#[path = "actor_upload_drain_tests.rs"]
mod tests;
