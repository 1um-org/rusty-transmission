//! Single-owner tracker scheduler. The session dispatches each upkeep batch and reports results.

use std::collections::BTreeMap;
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

impl DueScrape {
    pub fn log_name(&self) -> String {
        tracker_log_name(&self.url)
    }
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
    scrape_limits: BTreeMap<String, usize>,
    sequence: u64,
    scrape_paused: bool,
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
    }

    pub fn remove(&mut self, hash: InfoHash) {
        self.tiers.retain(|key, _| key.info_hash != hash);
        self.scrape_limits.retain(|url, _| {
            self.tiers.values().any(|tier| {
                tier.trackers
                    .iter()
                    .any(|tracker| tracker.scrape.as_ref() == Some(url))
            })
        });
    }

    pub fn queue_event(&mut self, hash: InfoHash, event: AnnounceEvent, now: i64) {
        for (key, tier) in &mut self.tiers {
            if key.info_hash == hash {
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
        }
    }

    pub fn manual_announce(&mut self, hash: InfoHash, now: i64) -> bool {
        let mut queued = false;
        for (key, tier) in &mut self.tiers {
            if key.info_hash == hash && tier.running && now >= tier.manual_at {
                tier.enqueue(AnnounceEvent::None, now);
                queued = true;
            }
        }
        queued
    }

    pub fn update_priority(&mut self, hash: InfoHash, done: bool, transferred: u64) {
        for (key, tier) in &mut self.tiers {
            if key.info_hash == hash {
                tier.done = done;
                tier.transferred = transferred;
            }
        }
    }

    pub fn request_scrape(&mut self, key: TierKey, now: i64) {
        if let Some(tier) = self.tiers.get_mut(&key)
            && (tier.running || self.scrape_paused)
        {
            tier.scrape_at = Some(round_scrape(now));
        }
    }

    pub fn tick(&mut self, now: i64) -> Upkeep {
        let mut batch = Upkeep::default();
        let mut eligible = Vec::new();
        for (&key, tier) in &mut self.tiers {
            if tier.can_scrape(now)
                && let Some(url) = tier
                    .trackers
                    .front()
                    .and_then(|tracker| tracker.scrape.as_ref())
            {
                let max = self
                    .scrape_limits
                    .get(url)
                    .copied()
                    .unwrap_or(MAX_MULTISCRAPE);
                if let Some(scrape) = batch.scrapes.iter_mut().find(|req| {
                    req.url == *url
                        && (req.hashes.len() < max || req.hashes.contains(&key.info_hash))
                }) {
                    scrape.tiers.push(key);
                    if !scrape.hashes.contains(&key.info_hash) {
                        scrape.hashes.push(key.info_hash);
                    }
                    tier.scraping = Some(scrape.sequence);
                } else if batch.scrapes.len() < MAX_SCRAPES_PER_TICK {
                    self.sequence = self.sequence.wrapping_add(1);
                    tier.scraping = Some(self.sequence);
                    batch.scrapes.push(DueScrape {
                        url: url.clone(),
                        hashes: vec![key.info_hash],
                        tiers: vec![key],
                        sequence: self.sequence,
                    });
                }
            }
            if tier.can_announce(now) {
                eligible.push((tier.priority(), key));
            }
        }
        eligible.sort_unstable();
        for (_, key) in eligible.into_iter().take(MAX_ANNOUNCES_PER_TICK) {
            if let Some(tier) = self.tiers.get_mut(&key)
                && let Some(tracker) = tier.trackers.front()
                && let Some(event) = tier.events.pop_front()
            {
                self.sequence = self.sequence.wrapping_add(1);
                tier.announcing = Some(self.sequence);
                let request = DueAnnounce {
                    tier: key,
                    tracker_id: tracker.id,
                    event,
                    url: tracker.announce.clone(),
                    tracker_token: tracker.token.clone(),
                    sequence: self.sequence,
                };
                log::debug!("Announcing to {}", request.log_name());
                batch.announces.push(request);
            }
        }
        batch
    }

    pub fn finish_announce(
        &mut self,
        request: &DueAnnounce,
        result: Result<AnnounceUpdate, TrackerFailure<'_>>,
        now: i64,
        rng: &mut RngMode,
    ) -> bool {
        let Some(tier) = self.tiers.get_mut(&request.tier) else {
            return false;
        };
        if tier.announcing != Some(request.sequence) {
            return false;
        }
        tier.announcing = None;
        match result {
            Ok(update) => tier.announce_success(request.event, update, now, self.scrape_paused),
            Err(failure) => {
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
        true
    }
}

fn at(now: i64, after: u64) -> i64 {
    now.saturating_add(i64::try_from(after).unwrap_or(i64::MAX))
}

fn round_scrape(when: i64) -> i64 {
    when.saturating_add((10 - when.rem_euclid(10)).rem_euclid(10))
}
