//! Send Stopped announces for torrents about to be removed, before their tiers are dropped.

use tr_codec::InfoHash;

use super::SessionActor;
use super::actor_discovery::TrackerJob;
use crate::discovery::announcer::AnnounceEvent;

impl SessionActor {
    pub(super) fn announce_stopped(&mut self, hashes: &[InfoHash]) {
        if hashes.is_empty() {
            return;
        }
        let now = self.inbox.seams.clock.now_unix();
        let announcer = &mut self.network.discovery.announcer;
        for hash in hashes {
            announcer.queue_event(*hash, AnnounceEvent::Stopped, now);
        }
        let due = announcer.tick(now);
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
