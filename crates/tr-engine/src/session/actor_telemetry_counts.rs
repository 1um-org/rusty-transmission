//! Torrent counts by state for the telemetry `meta` section.

use crate::session::actor::SessionActor;
use crate::stats::telemetry::MetaSnapshot;
use crate::torrent::TorrentState;
use crate::torrent::state::is_done;

impl SessionActor {
    #[inline(never)]
    pub(in crate::session::actor) fn torrent_counts(&self) -> MetaSnapshot {
        let mut m = MetaSnapshot::default();
        let queue = &self.inbox.state.torrents.queue_cfg;
        let now = self.inbox.seams.clock.now_unix();
        for e in self.inbox.state.torrents.torrents.values() {
            m.torrents_total += 1;
            let (local, tracker) = self.error_flags(e);
            m.torrents_errored += u64::from(local || tracker);
            m.torrents_errored_tracker += u64::from(tracker);
            m.torrents_errored_local += u64::from(local);
            match e.torrent.state {
                TorrentState::Stopped => m.torrents_paused += 1,
                TorrentState::Running => {
                    m.torrents_active += 1;
                    if is_done(e) {
                        m.torrents_seeding += 1;
                    } else {
                        m.torrents_downloading += 1;
                        m.torrents_stalled += u64::from(e.is_stalled(queue, now));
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
