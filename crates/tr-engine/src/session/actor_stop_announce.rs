//! Stopped announces for torrents about to be removed, and the undo when removal fails.

use tr_codec::InfoHash;

use super::SessionActor;
use super::actor_discovery::TrackerJob;
use crate::discovery::announcer::{AnnounceEvent, Upkeep};
use crate::torrent::TorrentState;

impl SessionActor {
    pub(super) fn announce_stopped(&mut self, hashes: &[InfoHash]) {
        self.announce_event(hashes, AnnounceEvent::Stopped);
    }

    /// A failed removal keeps the torrent Running, so its tiers must announce Started again.
    pub(super) fn reannounce_survivors(&mut self, hashes: &[InfoHash]) {
        let torrents = &self.inbox.state.torrents;
        let alive: Vec<_> = hashes
            .iter()
            .filter(|hash| {
                torrents
                    .id_by_hash(hash)
                    .and_then(|id| torrents.torrents.get(&id))
                    .is_some_and(|entry| entry.torrent.state == TorrentState::Running)
            })
            .copied()
            .collect();
        self.announce_event(&alive, AnnounceEvent::Started);
    }

    fn announce_event(&mut self, hashes: &[InfoHash], event: AnnounceEvent) {
        if hashes.is_empty() {
            return;
        }
        let now = self.inbox.seams.clock.now_unix();
        let announcer = &mut self.network.discovery.announcer;
        for hash in hashes {
            announcer.queue_event(*hash, event, now);
        }
        let due = announcer.tick(now);
        self.dispatch_upkeep(due);
    }

    pub(super) fn flush_due_announces(&mut self) {
        let now = self.inbox.seams.clock.now_unix();
        let due = self.network.discovery.announcer.tick(now);
        self.dispatch_upkeep(due);
    }

    pub(super) fn dispatch_upkeep(&mut self, due: Upkeep) {
        for job in due
            .scrapes
            .into_iter()
            .map(TrackerJob::Scrape)
            .chain(due.announces.into_iter().map(TrackerJob::Announce))
        {
            self.dispatch_tracker(job);
        }
    }
}
