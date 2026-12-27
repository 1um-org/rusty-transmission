//! Torrent counts by state for the telemetry `meta` section.

use crate::session::actor::SessionActor;
use crate::stats::telemetry::MetaSnapshot;
use crate::torrent::TorrentState;
use crate::torrent::queue::{idle_seconds_mono, is_stalled_stat};
use crate::torrent::state::{TorrentEntry, is_done};

impl SessionActor {
    /// The `is_stalled` of `torrent_get`.
    fn is_stalled(&self, entry: &TorrentEntry) -> bool {
        let queue = &self.inbox.state.torrents.queue_cfg;
        let idle = idle_seconds_mono(
            entry.activity(queue),
            entry.flags.last_active_mono_ms,
            self.now_utp(),
        );
        is_stalled_stat(
            idle,
            queue.queue_stalled_enabled,
            queue.queue_stalled_minutes,
        )
    }

    #[inline(never)]
    pub(in crate::session::actor) fn torrent_counts(&self) -> MetaSnapshot {
        let mut m = MetaSnapshot::default();
        for e in self.inbox.state.torrents.torrents.values() {
            m.torrents_total += 1;
            m.torrents_errored += u64::from(self.reports_error(e));
            match e.torrent.state {
                TorrentState::Stopped => m.torrents_paused += 1,
                TorrentState::Running => {
                    m.torrents_active += 1;
                    if is_done(e) {
                        m.torrents_seeding += 1;
                    } else {
                        m.torrents_downloading += 1;
                        m.torrents_stalled += u64::from(self.is_stalled(e));
                    }
                }
                TorrentState::Queued => m.torrents_queued += 1,
                TorrentState::Verifying => m.torrents_verifying += 1,
                TorrentState::Relocating(_) => m.torrents_relocating += 1,
            }
        }
        m
    }
}
