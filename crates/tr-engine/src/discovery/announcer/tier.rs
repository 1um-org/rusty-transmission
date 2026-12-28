use std::cmp::Reverse;
use std::collections::VecDeque;
use std::net::SocketAddr;

use tr_codec::metainfo::AnnounceEntry;

use super::{
    ANNOUNCE_INTERVAL, AnnounceEvent, AnnounceUpdate, Announcer, DueScrape, MANUAL_INTERVAL,
    MAX_MULTISCRAPE, SCRAPE_INTERVAL, SCRAPE_STEP, ScrapeUpdate, TierKey, TrackerCounts,
    TrackerFailure, at, round_scrape,
};
use crate::discovery::blocklist_telemetry::BlockCheck;
use crate::discovery::{DiscoveryPolicy, TrackerErrorKind};
use crate::seams::RngMode;

impl Announcer {
    pub fn finish_scrape(
        &mut self,
        request: &DueScrape,
        result: Result<ScrapeUpdate, TrackerFailure>,
        now: i64,
        rng: &mut RngMode,
    ) -> usize {
        self.finish_scrape_with_cause(request, result, now, rng, None)
    }

    pub fn finish_scrape_with_cause(
        &mut self,
        request: &DueScrape,
        result: Result<ScrapeUpdate, TrackerFailure>,
        now: i64,
        rng: &mut RngMode,
        cause: Option<&str>,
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
                        tracker.scrape_failures = 0;
                        if let Some(counts) = update.rows.get(&key.info_hash) {
                            tracker.update_counts(*counts);
                        }
                    }
                    SCRAPE_INTERVAL.max(update.min_interval)
                }
                Err(_) => tier.scrape_fail(rng),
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
            let reason = cause.unwrap_or(failure.kind.as_str());
            if let Some(msg) = self.record_tracker_warn(&request.url, "scrape", reason, now) {
                log::warn!("{msg}");
            }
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
    pub(super) bytes: super::accounting::Transfer,
    pub(super) trackers: VecDeque<Tracker>,
    pub(super) events: VecDeque<AnnounceEvent>,
    pub(super) announce_at: i64,
    pub(super) scrape_at: Option<i64>,
    pub(super) announcing: Option<(u64, AnnounceEvent)>,
    pub(super) stale_announce: bool,
    pub(super) retiring: Option<super::sched::Retiring>,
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
        let scrape = self
            .scrape_at
            .filter(|_| self.trackers.front().is_some_and(|t| t.scrape.is_some()));
        match (announce, scrape) {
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

    pub(super) fn abort_in_flight(&mut self, closing: bool) {
        // Rebind queues a fresh Started for running torrents.
        if self.in_flight_url().is_some_and(|u| closing || is_udp(u))
            && let Some((_, event)) = self.announcing.take()
            && !std::mem::take(&mut self.stale_announce)
            && matches!(event, AnnounceEvent::Completed | AnnounceEvent::Stopped)
        {
            self.events.push_front(event);
        }
        let scrape = self.trackers.front().and_then(|t| t.scrape.as_deref());
        if closing || scrape.is_some_and(is_udp) {
            self.scraping = None;
        }
        if closing {
            // The final tick has one slot per tier and a shared shutdown deadline.
            self.scrape_at = None;
            // Shutdown ticks one frozen instant, so a deferred `stopped` must already be due.
            self.announce_at = 0;
            self.events.retain(|event| *event == AnnounceEvent::Stopped);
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
            tracker.accept_announce(event, update.tracker_id);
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
    scrape_failures: u32,
    counts: TrackerCounts,
    pub(super) token: Option<String>,
    pub(super) accepted: bool,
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
            scrape_failures: 0,
            counts: TrackerCounts::default(),
            token: None,
            accepted: false,
        }
    }

    pub(super) fn accept_announce(&mut self, event: AnnounceEvent, token: Option<String>) {
        self.accepted = event != AnnounceEvent::Stopped;
        if let Some(token) = token.filter(|token| !token.is_empty()) {
            self.token = Some(token);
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

impl Tier {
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

    /// Back off a failed scrape without rotating or resetting a working announce tier.
    pub(super) fn scrape_fail(&mut self, rng: &mut RngMode) -> u64 {
        let failures = self.trackers.front_mut().map_or(0, |tracker| {
            tracker.scrape_failures = tracker.scrape_failures.saturating_add(1);
            tracker.scrape_failures
        });
        retry_delay(
            failures,
            if failures >= 2 {
                rng.next_u64().unwrap_or_default() % 60
            } else {
                0
            },
        )
    }
}

impl TrackerFailure {
    pub(super) fn unregistered(&self) -> bool {
        self.kind == TrackerErrorKind::UnregisteredTorrent
    }

    pub(super) fn scrape_too_long(&self) -> bool {
        matches!(
            self.kind,
            TrackerErrorKind::BadRequest | TrackerErrorKind::ScrapeTooLong
        )
    }
}

fn derive_scrape_url(url: &str) -> Option<String> {
    if let Some((prefix, tail)) = url.rsplit_once('/')
        && let Some(suffix) = tail.strip_prefix("announce")
    {
        Some(format!("{prefix}/scrape{suffix}"))
    } else {
        url.starts_with("udp:").then(|| url.to_owned())
    }
}

pub fn retry_delay(failures: u32, jitter: u64) -> u64 {
    let jitter = jitter % 60;
    match failures {
        0 => 0,
        1 => 20,
        2 => 300 + jitter,
        3 => 900 + jitter,
        4 => 1800 + jitter,
        5 => 3600 + jitter,
        _ => 7200 + jitter,
    }
}

#[inline(never)]
fn filter_peers_inner(
    policy: DiscoveryPolicy,
    blocked: &mut dyn FnMut(std::net::IpAddr) -> bool,
    peers: &mut dyn Iterator<Item = SocketAddr>,
) -> Vec<SocketAddr> {
    peers
        .filter(|peer| {
            peer.port() != 0
                && policy.family_policy().allows_addr(*peer)
                && !peer.ip().is_unspecified()
                && !peer.ip().is_multicast()
                && !blocked(peer.ip())
        })
        .collect()
}

/// Drops unusable tracker peers. Pass `&mut Blocklist` to count each blocklisted peer as a hit.
pub fn filter_tracker_peers(
    policy: DiscoveryPolicy,
    mut blocklist: impl BlockCheck,
    peers: impl IntoIterator<Item = SocketAddr>,
) -> Vec<SocketAddr> {
    let mut blocked = |ip| blocklist.hit(ip);
    let mut it = peers.into_iter();
    filter_peers_inner(policy, &mut blocked, &mut it)
}

#[cfg(test)]
#[path = "tier_tests.rs"]
mod tests;
