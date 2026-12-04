//! Per-torrent row construction for `torrent_get`.

use crate::bandwidth::{BandwidthScope, Direction, TorrentKey};
use crate::session::actor::SessionActor;
use crate::torrent::limits::SessionLimitValues;
use crate::torrent::state::TorrentEntry;
use crate::view::TorrentGetId;

use super::actor_view_metrics::Lazy;
use super::actor_view_scratch::Scratch;
use crate::view::torrent_nested::PeerView;
use crate::view::torrent_scalars::{TorrentMetrics, TorrentView};

pub(super) fn matches_id(t: &crate::torrent::Torrent, id: &TorrentGetId, cutoff: i64) -> bool {
    match id {
        TorrentGetId::Id(id) => t.id.0 == u64::from(*id),
        TorrentGetId::Hash(hash) => t.info_hash == *hash,
        TorrentGetId::RecentlyActive => t.date_changed() > cutoff,
    }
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
    pub(super) fn torrent_views<'a>(
        &'a self,
        slice: &[&'a TorrentEntry],
        extras: (&'a [Scratch], &'a [Vec<PeerView<'a>>]),
        dir: &'a std::path::Path,
        limit_defaults: SessionLimitValues,
        need: [bool; 5],
        lazy: Lazy,
    ) -> Vec<TorrentView<'a>> {
        slice
            .iter()
            .zip(extras.0.iter().zip(extras.1))
            .map(|(&entry, (scratch, peers))| {
                self.torrent_view(entry, (scratch, peers), dir, limit_defaults, need, lazy)
            })
            .collect()
    }

    pub(super) fn torrent_view<'a>(
        &'a self,
        entry: &'a TorrentEntry,
        (scratch, peers): (&'a Scratch, &'a [PeerView<'a>]),
        dir: &'a std::path::Path,
        limit_defaults: SessionLimitValues,
        need: [bool; 5],
        lazy: Lazy,
    ) -> TorrentView<'a> {
        let [need_dl, need_ul, need_qpos, need_pconn, need_swarm] = need;
        let state = &self.inbox.state;
        let id = entry.torrent.id;
        let scope = BandwidthScope::Torrent(TorrentKey::from(id));
        let swarm = if need_swarm {
            let mut s = self.network.book.swarm_stats(&self.network.manager, id);
            s.webseeds_sending_to_us = self.work.webseeds.sending_to(id);
            s
        } else if need_pconn {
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
        let mut metrics = TorrentMetrics {
            magnet: state.magnets.get(&entry.torrent.info_hash),
            swarm,
            queue_position: if need_qpos {
                state.torrents.queue.get_pos(id)
            } else {
                0
            },
            rate_download: if need_dl || lazy.needs_rates() {
                self.rate(scope, Direction::Download)
            } else {
                0
            },
            rate_upload: if need_ul || lazy.needs_rates() {
                self.rate(scope, Direction::Upload)
            } else {
                0
            },
            ..TorrentMetrics::default()
        };
        self.fill_lazy_metrics(entry, limit_defaults, lazy, &mut metrics);
        Self::apply_scratch(scratch, peers, &mut metrics);
        TorrentView {
            entry,
            queue: &state.torrents.queue_cfg,
            limit_defaults,
            torrent_dir: dir,
            metrics,
        }
    }
}
