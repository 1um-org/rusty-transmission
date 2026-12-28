//! Re-queueing after local resource refusals.

use super::stats::at;
use super::{AnnounceEvent, Announcer, DueAnnounce, DueScrape};

impl Announcer {
    /// Re-queue a dispatched announce after a local resource refusal, without penalising the tracker.
    pub fn defer_announce(&mut self, request: &DueAnnounce, now: i64) -> bool {
        let now = self.mono(now);
        let Some(tier) = self.tiers.get_mut(&request.tier) else {
            return false;
        };
        if tier.announcing != Some((request.sequence, request.event)) {
            return false;
        }
        tier.announcing = None;
        if std::mem::take(&mut tier.stale_announce) {
            self.reindex(request.tier);
            return false;
        }
        if tier.running
            || matches!(
                request.event,
                AnnounceEvent::Completed | AnnounceEvent::Stopped
            )
        {
            tier.events.push_front(request.event);
        }
        tier.announce_at = at(now, 1);
        self.reindex(request.tier);
        true
    }

    /// Re-queue a dispatched scrape after a local resource refusal, without penalising the tracker.
    pub fn defer_scrape(&mut self, request: &DueScrape, now: i64) -> usize {
        let now = self.mono(now);
        let mut matched = 0;
        for key in &request.tiers {
            if let Some(tier) = self.tiers.get_mut(key)
                && tier.scraping == Some(request.sequence)
            {
                tier.scraping = None;
                tier.scrape_at = (tier.running || self.scrape_paused).then(|| at(now, 1));
                matched += 1;
            }
        }
        for key in &request.tiers {
            self.reindex(*key);
        }
        matched
    }
}
