//! Single-owner tracker scheduler. The session dispatches each upkeep batch and reports results.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use tr_codec::InfoHash;
use tr_codec::metainfo::AnnounceList;
use tr_codec::url::{Url, tracker_log_name};
pub use tr_codec::wire::tracker_dht::UdpEvent as AnnounceEvent;

use crate::seams::RngMode;

#[path = "announcer_tier.rs"]
mod announcer_tier;
use announcer_tier::{Tier, Tracker};
pub use announcer_tier::{filter_tracker_peers, retry_delay};
mod accounting;
mod sched;
mod stats;
mod telemetry;
pub use stats::{AnnounceAttemptInfo, TrackerRunState};
use stats::{at, round_scrape};
#[cfg(test)]
mod tests;

pub const UPKEEP_INTERVAL: Duration = Duration::from_millis(500);
pub const MAX_ANNOUNCES_PER_TICK: usize = 20;
pub const MAX_SCRAPES_PER_TICK: usize = 20;
const MAX_MULTISCRAPE: usize = 60;
const SCRAPE_STEP: usize = 5;
const ANNOUNCE_INTERVAL: u64 = 600;
const MANUAL_INTERVAL: u64 = 120;
const SCRAPE_INTERVAL: u64 = 1800;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TierKey {
    pub info_hash: InfoHash,
    pub tier: u32,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TrackerCounts {
    pub seeders: Option<u64>,
    pub leechers: Option<u64>,
    pub downloads: Option<u64>,
    pub downloaders: Option<u64>,
}

#[derive(Default)]
pub struct AnnounceUpdate {
    pub interval: u64,
    pub min_interval: u64,
    pub counts: TrackerCounts,
    pub tracker_id: Option<String>,
}

#[derive(Default)]
pub struct ScrapeUpdate {
    pub min_interval: u64,
    pub rows: BTreeMap<InfoHash, TrackerCounts>,
}

pub struct TrackerFailure<'a> {
    pub message: &'a str,
    pub retry_after: u64,
}

pub struct DueAnnounce {
    pub tier: TierKey,
    pub tracker_id: u32,
    pub event: AnnounceEvent,
    pub url: String,
    pub tracker_token: Option<String>,
    pub(crate) bytes: accounting::Transfer,
    sequence: u64,
}

impl DueAnnounce {
    pub fn log_name(&self) -> String {
        tracker_log_name(&self.url)
    }
}

pub struct DueScrape {
    pub url: String,
    pub hashes: Vec<InfoHash>,
    tiers: Vec<TierKey>,
    sequence: u64,
}

#[derive(Default)]
pub struct Upkeep {
    /// Dispatch scrapes before announces.
    pub scrapes: Vec<DueScrape>,
    pub announces: Vec<DueAnnounce>,
}

#[derive(Default)]
pub struct Announcer {
    tiers: BTreeMap<TierKey, Tier>,
    due: BTreeSet<(i64, TierKey)>,
    clock: Option<(i64, i64)>,
    scrape_limits: BTreeMap<String, usize>,
    sequence: u64,
    scrape_paused: bool,
    counters: crate::discovery::telemetry::DiscoveryCounters,
}

impl Announcer {
    pub fn new(scrape_paused: bool) -> Self {
        Self {
            scrape_paused,
            ..Self::default()
        }
    }

    /// Replace tracker tiers for a torrent. In-flight results from removed tiers become stale.
    pub fn register(&mut self, hash: InfoHash, trackers: &AnnounceList, now: i64) {
        let now = self.mono(now);
        self.remove(hash);
        for entry in trackers.entries() {
            if Url::parse_tracker(&entry.announce).is_ok() {
                let tier = self
                    .tiers
                    .entry(TierKey {
                        info_hash: hash,
                        tier: entry.tier,
                    })
                    .or_default();
                tier.trackers.push_back(Tracker::new(entry));
                if self.scrape_paused {
                    tier.scrape_at = Some(round_scrape(now));
                }
            }
        }
        for key in self.keys_of(hash) {
            self.reindex(key);
        }
    }

    pub fn queue_event(&mut self, hash: InfoHash, event: AnnounceEvent, now: i64) {
        let now = self.mono(now);
        for key in self.keys_of(hash) {
            if let Some(tier) = self.tiers.get_mut(&key) {
                match event {
                    AnnounceEvent::Started => tier.running = true,
                    AnnounceEvent::Stopped => {
                        tier.running = false;
                        if !self.scrape_paused {
                            tier.scrape_at = None;
                        }
                    }
                    AnnounceEvent::Completed | AnnounceEvent::None => {}
                }
                tier.enqueue(event, now);
            }
            self.reindex(key);
        }
    }

    pub fn manual_announce(&mut self, hash: InfoHash, now: i64) -> bool {
        let now = self.mono(now);
        let mut queued = false;
        for key in self.keys_of(hash) {
            if let Some(tier) = self.tiers.get_mut(&key)
                && tier.running
                && now >= tier.manual_at
                && tier.announcing.is_none()
            {
                tier.enqueue(AnnounceEvent::None, now);
                queued = true;
            }
            self.reindex(key);
        }
        queued
    }

    pub fn abort_udp_in_flight(&mut self) {
        self.abort_in_flight(false);
    }

    pub fn abort_in_flight(&mut self, closing: bool) {
        let keys: Vec<_> = self.tiers.keys().copied().collect();
        for key in keys {
            if let Some(tier) = self.tiers.get_mut(&key) {
                tier.abort_in_flight(closing);
            }
            self.reindex(key);
        }
    }

    pub fn update_priority(&mut self, hash: InfoHash, done: bool, transferred: u64) {
        for key in self.keys_of(hash) {
            if let Some(tier) = self.tiers.get_mut(&key) {
                tier.done = done;
                tier.transferred = transferred;
            }
        }
    }

    pub fn request_scrape(&mut self, key: TierKey, now: i64) {
        let now = self.mono(now);
        if let Some(tier) = self.tiers.get_mut(&key)
            && (tier.running || self.scrape_paused)
        {
            tier.scrape_at = Some(round_scrape(now));
        }
        self.reindex(key);
    }

    pub fn finish_announce(
        &mut self,
        request: &DueAnnounce,
        result: Result<AnnounceUpdate, TrackerFailure<'_>>,
        now: i64,
        rng: &mut RngMode,
    ) -> bool {
        let (unix, now) = (now, self.mono(now));
        let Some(tier) = self.tiers.get_mut(&request.tier) else {
            return false;
        };
        if tier.announcing != Some((request.sequence, request.event)) {
            return false;
        }
        tier.announcing = None;
        let (msg, ok) = match &result {
            Ok(_) => ("Success", true),
            Err(f) => (f.message, false),
        };
        tier.record_announce(unix, msg, ok);
        match result {
            Ok(update) => {
                tier.accept_transfer(request);
                tier.last_error = None;
                tier.announce_success(request.event, update, now, self.scrape_paused);
            }
            Err(failure) => {
                tier.last_error = Some(failure.message.to_owned());
                let tracker_name = request.log_name();
                let retry = tier.fail(rng).max(failure.retry_after);
                log::warn!("Tracker announce failed at {tracker_name}");
                if !failure.unregistered()
                    && (tier.running
                        || matches!(
                            request.event,
                            AnnounceEvent::Completed | AnnounceEvent::Stopped
                        ))
                {
                    tier.events.push_front(request.event);
                    tier.announce_at = at(now, retry);
                }
                tier.manual_at = at(now, MANUAL_INTERVAL);
            }
        }
        self.reindex(request.tier);
        true
    }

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
