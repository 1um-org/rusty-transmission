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
mod defer;
mod sched;
mod stats;
mod telemetry;
mod warn;
pub use stats::{AnnounceAttemptInfo, TrackerRunState};
use stats::{at, round_scrape};
use warn::WarnGroupState;
pub use warn::tracker_group_id;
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
    /// `(peer_id, key)` to send instead of the torrent's current ones.
    pub(crate) retired: Option<([u8; 20], u32)>,
    sequence: u64,
}

impl DueAnnounce {
    pub fn log_name(&self) -> String {
        tracker_log_name(&self.url)
    }

    pub fn group_id(&self) -> String {
        tracker_group_id(&self.url)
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
    warn_groups: BTreeMap<u32, WarnGroupState>,
}

impl Announcer {
    pub fn new(scrape_paused: bool) -> Self {
        Self {
            scrape_paused,
            ..Self::default()
        }
    }

    /// Applies a runtime change to scraping of paused torrents.
    pub fn set_scrape_paused(&mut self, scrape_paused: bool, now: i64) {
        if self.scrape_paused == scrape_paused {
            return;
        }
        let now = self.mono(now);
        self.scrape_paused = scrape_paused;
        let keys: Vec<_> = self.tiers.keys().copied().collect();
        for key in keys {
            if let Some(tier) = self.tiers.get_mut(&key)
                && !tier.running
            {
                tier.scrape_at = scrape_paused.then(|| round_scrape(now));
            }
            self.reindex(key);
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

    /// Queues a best-effort `stopped` under `identity`, the one the torrent is giving up.
    /// Queue the `started` for the new identity afterwards.
    pub fn retire_identity(&mut self, hash: InfoHash, identity: ([u8; 20], u32), now: i64) {
        let now = self.mono(now);
        for key in self.keys_of(hash) {
            if let Some(tier) = self.tiers.get_mut(&key) {
                tier.retiring = Some(identity);
                tier.enqueue(AnnounceEvent::Stopped, now);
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
        self.finish_announce_with_cause(request, result, now, rng, None)
    }

    pub fn finish_announce_with_cause(
        &mut self,
        request: &DueAnnounce,
        result: Result<AnnounceUpdate, TrackerFailure<'_>>,
        now: i64,
        rng: &mut RngMode,
        cause: Option<&str>,
    ) -> bool {
        let (unix, now) = (now, self.mono(now));
        let Some(tier) = self.tiers.get_mut(&request.tier) else {
            return false;
        };
        if tier.announcing != Some((request.sequence, request.event)) {
            return false;
        }
        tier.announcing = None;
        // The old row's `stopped` is tried once, so it cannot hold back the new `started`.
        let retired = tier.retiring.take().is_some() && request.event == AnnounceEvent::Stopped;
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
                let retry = tier.fail(rng).max(failure.retry_after);
                if !retired
                    && !failure.unregistered()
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
                let reason = cause.unwrap_or(failure.message);
                if let Some(msg) = self.record_tracker_warn(&request.url, "announce", reason, now) {
                    log::warn!("{msg}");
                }
            }
        }
        self.reindex(request.tier);
        true
    }
}

#[cfg(test)]
mod scrape_toggle_tests {
    use super::*;

    #[test]
    fn toggling_scrape_paused_schedules_and_clears_idle_tiers() {
        let mut list = AnnounceList::new();
        list.add("http://tracker.example/announce", 0);
        let mut announcer = Announcer::new(false);
        announcer.register(InfoHash::from_bytes([1; 20]), &list, 100);
        let scheduled = |a: &Announcer| a.tiers.values().all(|t| t.scrape_at.is_some());
        assert!(!scheduled(&announcer));
        announcer.set_scrape_paused(true, 100);
        assert!(scheduled(&announcer));
        announcer.set_scrape_paused(false, 100);
        assert!(!scheduled(&announcer));
    }
}
