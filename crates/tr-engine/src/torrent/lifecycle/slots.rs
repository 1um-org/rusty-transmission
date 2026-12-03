//! Allocation-free free-slot check used when starting a stopped torrent.

use super::{TResult, TorrentLifecycle};
use crate::error::TorrentError;
use crate::torrent::TorrentId;
use crate::torrent::queue::is_stalled_for_queue;
use crate::torrent::state::{Activity, QueueDirection, is_complete, queue_direction};

impl TorrentLifecycle {
    /// Counts active slots only when a stopped torrent could actually be queued.
    pub(super) fn start_would_queue(&self, id: TorrentId, now: i64) -> TResult<bool> {
        let e = self.torrents.get(&id).ok_or(TorrentError::NotFound)?;
        if e.activity(&self.queue_cfg) != Activity::Stopped {
            return Ok(false);
        }
        let cfg = &self.queue_cfg;
        let (enabled, max, target) = match queue_direction(is_complete(&e.torrent)) {
            QueueDirection::Up => (cfg.seed_queue_enabled, cfg.seed_queue_size, Activity::Seed),
            QueueDirection::Down => (
                cfg.download_queue_enabled,
                cfg.download_queue_size,
                Activity::Download,
            ),
        };
        if !enabled {
            return Ok(false);
        }
        // Early exit once the slots are exhausted.
        let mut active = 0usize;
        for other in self.torrents.values() {
            let c = other.to_candidate(cfg, now);
            let stalled = is_stalled_for_queue(
                c.idle_secs,
                cfg.queue_stalled_enabled,
                cfg.queue_stalled_minutes,
            );
            if c.activity == target && !stalled {
                active += 1;
                if active >= max {
                    return Ok(true);
                }
            }
        }
        Ok(max == 0)
    }
}
