use std::cmp::Reverse;
use std::collections::VecDeque;

use tr_codec::metainfo::AnnounceEntry;

use super::{
    ANNOUNCE_INTERVAL, AnnounceEvent, AnnounceUpdate, Announcer, DueScrape, MANUAL_INTERVAL,
    MAX_MULTISCRAPE, SCRAPE_INTERVAL, SCRAPE_STEP, ScrapeUpdate, TierKey, TrackerCounts,
    TrackerFailure, at, round_scrape,
};
use crate::seams::RngMode;

#[path = "announcer_tier/util.rs"]
mod util;
use util::derive_scrape_url;
pub use util::{filter_tracker_peers, retry_delay};

impl Announcer {
    pub fn finish_scrape(
        &mut self,
        request: &DueScrape,
        result: Result<ScrapeUpdate, TrackerFailure<'_>>,
        now: i64,
        rng: &mut RngMode,
    ) -> usize {
        let now = self.mono(now);
        let mut matched = 0;
        for key in &request.tiers {
            let Some(tier) = self.tiers.get_mut(key) else {
                continue;
            };
            if tier.scraping != Some(request.sequence) {
                continue;
            }
            tier.scraping = None;
            matched += 1;
            let interval = match &result {
                Ok(update) => {
                    if let Some(tracker) = tier.trackers.front_mut() {
                        tracker.failures = 0;
                        if let Some(counts) = update.rows.get(&key.info_hash) {
                            tracker.update_counts(*counts);
                        }
                    }
                    SCRAPE_INTERVAL.max(update.min_interval)
                }
                Err(failure) => tier.fail(rng).max(failure.retry_after),
            };
            tier.scrape_at =
                (tier.running || self.scrape_paused).then(|| round_scrape(at(now, interval)));
        }
        for key in &request.tiers {
            self.reindex(*key);
        }
        if matched != 0
            && let Err(failure) = result
        {
            let label = request.log_name();
            log::debug!("Tracker scrape failed at {label}");
            if failure.scrape_too_long() {
                let limit = self
                    .scrape_limits
                    .entry(request.url.clone())
                    .or_insert(MAX_MULTISCRAPE);
                if *limit >= request.hashes.len() {
                    *limit = limit.saturating_sub(SCRAPE_STEP).max(1);
                }
            }
        }
        matched
    }

    pub fn counts(&self, key: TierKey) -> Option<TrackerCounts> {
        self.tiers
            .get(&key)?
            .trackers
            .front()
            .map(|tracker| tracker.counts)
    }
}

#[derive(Default)]
pub(super) struct Tier {
    pub(super) trackers: VecDeque<Tracker>,
    pub(super) events: VecDeque<AnnounceEvent>,
    pub(super) announce_at: i64,
    pub(super) scrape_at: Option<i64>,
    pub(super) announcing: Option<u64>,
    pub(super) scraping: Option<u64>,
    announce_interval: Option<u64>,
    manual_interval: Option<u64>,
    pub(super) manual_at: i64,
    pub(super) running: bool,
    pub(super) done: bool,
    pub(super) transferred: u64,
    pub(super) due_key: Option<i64>,
    pub(super) last_error: Option<String>,
    pub(super) announce_started_at: Option<i64>,
    pub(super) last_announce: Option<super::AnnounceAttemptInfo>,
}

impl Tier {
    /// Earliest time this tier needs service; `None` while in flight or idle.
    pub(super) fn due_at(&self) -> Option<i64> {
        if self.announcing.is_some() || self.scraping.is_some() {
            return None;
        }
        let announce = (!self.events.is_empty()).then_some(self.announce_at);
        match (announce, self.scrape_at) {
            (Some(a), Some(s)) => Some(a.min(s)),
            (a, s) => a.or(s),
        }
    }

    pub(super) fn enqueue(&mut self, event: AnnounceEvent, now: i64) {
        if event == AnnounceEvent::Stopped {
            let completed = self.events.contains(&AnnounceEvent::Completed);
            self.events.clear();
            if completed {
                self.events.push_back(AnnounceEvent::Completed);
            }
        }
        while self
            .events
            .back()
            .is_some_and(|&last| last == AnnounceEvent::None || last == event)
        {
            self.events.pop_back();
        }
        self.events.push_back(event);
        self.announce_at = now;
    }

    pub(super) fn priority(&self) -> (Reverse<u8>, Reverse<u64>, bool, Reverse<u64>, i64) {
        let priority = self
            .events
            .iter()
            .map(|event| match event {
                AnnounceEvent::None => 0,
                AnnounceEvent::Started => 1,
                AnnounceEvent::Completed => 2,
                AnnounceEvent::Stopped => 3,
            })
            .max()
            .unwrap_or(0);
        let swarm = self.trackers.front().map_or(0, |tracker| {
            tracker
                .counts
                .leechers
                .unwrap_or(0)
                .saturating_add(tracker.counts.downloaders.unwrap_or(0))
        });
        (
            Reverse(priority),
            Reverse(swarm),
            self.done,
            Reverse(self.transferred),
            self.announce_at,
        )
    }

    /// Clear orphaned in-flight markers after a rebind drops the sockets.
    pub(super) fn abort_udp_in_flight(&mut self) {
        if let Some(tracker) = self.trackers.front() {
            if is_udp(&tracker.announce) {
                self.announcing = None;
            }
            if tracker.scrape.as_deref().is_some_and(is_udp) {
                self.scraping = None;
            }
        }
    }

    pub(super) fn can_announce(&self, now: i64) -> bool {
        self.announcing.is_none()
            && self.scraping.is_none()
            && !self.events.is_empty()
            && self.announce_at <= now
    }

    pub(super) fn can_scrape(&self, now: i64) -> bool {
        self.scraping.is_none()
            && self.announcing.is_none()
            && self.scrape_at.is_some_and(|deadline| deadline <= now)
    }

    pub(super) fn fail(&mut self, rng: &mut RngMode) -> u64 {
        if let Some(mut tracker) = self.trackers.pop_front() {
            tracker.failures = tracker.failures.saturating_add(1);
            self.trackers.push_back(tracker);
        }
        self.announce_interval = None;
        self.manual_interval = None;
        let failures = self.trackers.front().map_or(0, |tracker| tracker.failures);
        retry_delay(
            failures,
            if failures >= 2 {
                rng.next_u64().unwrap_or_default() % 60
            } else {
                0
            },
        )
    }

    pub(super) fn announce_success(
        &mut self,
        event: AnnounceEvent,
        update: AnnounceUpdate,
        now: i64,
        scrape_paused: bool,
    ) {
        self.announce_interval = (update.interval != 0)
            .then_some(update.interval)
            .or(self.announce_interval);
        self.manual_interval = (update.min_interval != 0)
            .then_some(update.min_interval)
            .or(self.manual_interval);
        self.manual_at = at(now, self.manual_interval.unwrap_or(MANUAL_INTERVAL));
        if let Some(tracker) = self.trackers.front_mut() {
            tracker.failures = 0;
            tracker.update_counts(update.counts);
            if let Some(token) = update.tracker_id.filter(|token| !token.is_empty()) {
                tracker.token = Some(token);
            }
        }
        if self.running && event != AnnounceEvent::Stopped && self.events.is_empty() {
            self.enqueue(
                AnnounceEvent::None,
                at(now, self.announce_interval.unwrap_or(ANNOUNCE_INTERVAL)),
            );
        }
        if self.running || scrape_paused {
            let counts = update.counts;
            if counts.seeders.is_some() && counts.leechers.is_some() && counts.downloads.is_some() {
                self.scrape_at = Some(round_scrape(at(now, SCRAPE_INTERVAL)));
            } else {
                self.scrape_at.get_or_insert(round_scrape(now));
            }
        }
    }
}

pub(super) struct Tracker {
    pub(super) id: u32,
    pub(super) announce: String,
    pub(super) scrape: Option<String>,
    failures: u32,
    counts: TrackerCounts,
    pub(super) token: Option<String>,
}

impl Tracker {
    pub(super) fn new(entry: &AnnounceEntry) -> Self {
        Self {
            id: entry.id,
            announce: entry.announce.clone(),
            scrape: entry
                .scrape
                .clone()
                .or_else(|| derive_scrape_url(&entry.announce)),
            failures: 0,
            counts: TrackerCounts::default(),
            token: None,
        }
    }

    fn update_counts(&mut self, counts: TrackerCounts) {
        self.counts = TrackerCounts {
            seeders: counts.seeders.or(self.counts.seeders),
            leechers: counts.leechers.or(self.counts.leechers),
            downloads: counts.downloads.or(self.counts.downloads),
            downloaders: counts.downloaders.or(self.counts.downloaders),
        };
    }
}

fn is_udp(url: &str) -> bool {
    url.get(..6)
        .is_some_and(|s| s.eq_ignore_ascii_case("udp://"))
}

impl TrackerFailure<'_> {
    pub(super) fn unregistered(&self) -> bool {
        let message = self.message.to_ascii_lowercase();
        message.contains("unregistered torrent") || message.contains("torrent not registered")
    }

    fn scrape_too_long(&self) -> bool {
        let message = self.message.to_ascii_lowercase();
        ["bad request", "get string too long", "uri too long"]
            .iter()
            .any(|text| message.contains(text))
    }
}
