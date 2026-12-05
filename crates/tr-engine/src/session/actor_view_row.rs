//! Per-torrent row construction for `torrent_get`.

use std::path::Path;

use tr_codec::json::Value;

use crate::bandwidth::{BandwidthScope, Direction, TorrentKey};
use crate::session::actor::SessionActor;
use crate::torrent::limits::SessionLimitValues;
use crate::torrent::state::TorrentEntry;
use crate::view::TorrentGetFormat;

use super::actor_view_metrics::Lazy;
use super::actor_view_scratch::Scratch;
use crate::view::torrent_nested::PeerView;
use crate::view::torrent_scalars::{TorrentMetrics, TorrentView};

#[derive(Clone, Copy)]
pub(super) struct RowCtx<'d, 'f> {
    pub(super) fields: &'f [&'f str],
    pub(super) format: TorrentGetFormat,
    pub(super) now: i64,
    pub(super) dir: &'d Path,
    pub(super) limit_defaults: SessionLimitValues,
    pub(super) lazy: Lazy,
}

/// O(1) bytes still missing: completed block count, with the short last block accounted for.
pub(super) fn missing_bytes(torrent: &crate::torrent::Torrent) -> u64 {
    let (blocks, done) = (torrent.blocks, &torrent.completed_blocks);
    let last = blocks
        .block_count()
        .checked_sub(1)
        .filter(|&l| done.test(l as usize));
    let full = (done.count() as u64).saturating_sub(u64::from(last.is_some()));
    let have = full * u64::from(tr_codec::geometry::BlockInfo::BLOCK_SIZE)
        + last.map_or(0, |l| u64::from(blocks.block_size_at(l)));
    blocks.total_size().saturating_sub(have)
}

impl SessionActor {
    pub(super) fn project_rows<'a>(
        &'a self,
        entries: impl Iterator<Item = &'a TorrentEntry>,
        ctx: RowCtx<'_, '_>,
        offset: usize,
        max_rows: Option<usize>,
    ) -> (Vec<Value>, bool) {
        let take_cap = max_rows.map_or(usize::MAX, |n| n.saturating_add(1));
        let cap = max_rows.unwrap_or_else(|| entries.size_hint().0);
        let mut rows = Vec::with_capacity(cap);
        let mut has_more = false;
        let mut scratch = Scratch::default();
        let mut peers = Vec::new();
        for entry in entries.skip(offset).take(take_cap) {
            if max_rows.is_some_and(|n| rows.len() >= n) {
                has_more = true;
                break;
            }
            if ctx.lazy.needs_scratch() {
                self.fill_scratch(entry, ctx.lazy, &mut scratch);
                if ctx.lazy.peers {
                    self.fill_peer_views(entry.torrent.id, &mut peers);
                }
            }
            let view = self.torrent_view(
                entry,
                (&scratch, &peers),
                ctx.dir,
                ctx.limit_defaults,
                ctx.lazy,
            );
            rows.push(view.project(ctx.fields, ctx.format, ctx.now));
        }
        (rows, has_more)
    }

    pub(super) fn torrent_view<'a>(
        &'a self,
        entry: &'a TorrentEntry,
        (scratch, peers): (&'a Scratch<'a>, &'a [PeerView<'a>]),
        dir: &'a Path,
        limit_defaults: SessionLimitValues,
        lazy: Lazy,
    ) -> TorrentView<'a> {
        let state = &self.inbox.state;
        let id = entry.torrent.id;
        let scope = BandwidthScope::Torrent(TorrentKey::from(id));
        let swarm = if lazy.needs_swarm() {
            let mut s = self.network.book.swarm_stats(&self.network.manager, id);
            s.webseeds_sending_to_us = self.work.webseeds.sending_to(id);
            s
        } else if lazy.peers_connected {
            let n = self
                .network
                .manager
                .swarm(id)
                .map_or(0, |s| s.connected.len());
            crate::torrent::peers_stats::SwarmStats {
                peers_connected: u16::try_from(n).unwrap_or(u16::MAX),
                ..Default::default()
            }
        } else {
            Default::default()
        };
        let magnet = (!entry.torrent.has_metadata() && !state.magnets.is_empty())
            .then(|| state.magnets.get(&entry.torrent.info_hash))
            .flatten();
        let mut metrics = TorrentMetrics {
            magnet,
            swarm,
            queue_position: if lazy.queue_position {
                state.torrents.queue.get_pos(id)
            } else {
                0
            },
            rate_download: if lazy.rate_download || lazy.needs_rates() {
                self.rate(scope, Direction::Download)
            } else {
                0
            },
            rate_upload: if lazy.rate_upload || lazy.needs_rates() {
                self.rate(scope, Direction::Upload)
            } else {
                0
            },
            ..TorrentMetrics::default()
        };
        self.fill_lazy_metrics(entry, limit_defaults, lazy, &mut metrics);
        if lazy.needs_scratch() {
            Self::apply_scratch(scratch, peers, &mut metrics);
        }
        TorrentView {
            entry,
            queue: &state.torrents.queue_cfg,
            limit_defaults,
            torrent_dir: dir,
            metrics,
        }
    }
}
