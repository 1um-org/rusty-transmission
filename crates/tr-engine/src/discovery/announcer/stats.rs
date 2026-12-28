//! Read-only tracker projections for `torrent_get` rows.

use tr_codec::InfoHash;
use tr_codec::url::Url;

use super::{Announcer, Tier, TierKey, TrackerErrorKind, TrackerFailure};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TrackerRunState {
    Inactive,
    Waiting,
    Queued,
    Active,
}

#[derive(Clone)]
pub struct AnnounceAttemptInfo {
    pub started_at: i64,
    pub finished_at: i64,
    pub result: String,
    pub succeeded: bool,
    pub timed_out: bool,
    /// Peers in the response, before filtering; `None` until a response arrived.
    pub peers: Option<u32>,
}

pub struct TrackerRow {
    pub id: u32,
    pub tier: usize,
    pub announce_url: String,
    pub scrape_url: String,
    pub host_and_port: String,
    pub sitename: String,
    pub backup: bool,
    pub state: TrackerRunState,
    pub next_at: Option<i64>,
    pub scrape_state: TrackerRunState,
    pub next_scrape_at: Option<i64>,
    pub seeders: Option<u32>,
    pub leechers: Option<u32>,
    pub downloads: Option<u32>,
    pub downloaders: Option<u32>,
    pub last_announce: Option<AnnounceAttemptInfo>,
}

impl Announcer {
    fn tiers_of(&self, hash: InfoHash) -> impl Iterator<Item = (&TierKey, &Tier)> {
        let lo = TierKey {
            info_hash: hash,
            tier: 0,
        };
        let hi = TierKey {
            info_hash: hash,
            tier: u32::MAX,
        };
        self.tiers.range(lo..=hi)
    }

    /// Whether any tracker tier for `hash` is currently marked running.
    pub fn is_running(&self, hash: InfoHash) -> bool {
        self.tiers_of(hash).any(|(_, tier)| tier.running)
    }

    /// Whether a tier of `hash` has an announce in flight or waiting to be sent, `stopped` included.
    pub fn has_pending_announce(&self, hash: InfoHash) -> bool {
        self.tiers_of(hash).any(|(_, tier)| {
            !tier.trackers.is_empty() && (tier.announcing.is_some() || !tier.events.is_empty())
        })
    }

    /// Per-tracker stats for every tier of `hash`; the first tracker of a tier carries its counts.
    pub fn tracker_stats(&self, hash: InfoHash) -> Vec<TrackerRow> {
        let mut rows = Vec::new();
        let narrow = |v: Option<u64>| v.and_then(|n| u32::try_from(n).ok());
        // The monotonic time of the last upkeep; every deadline is on the same clock.
        let now = self.clock.map_or(0, |(_, mono)| mono);
        for (&key, tier) in self.tiers_of(hash) {
            let counts = self.counts(key);
            let state = if tier.announcing.is_some() {
                TrackerRunState::Active
            } else if !tier.running {
                TrackerRunState::Inactive
            } else if !tier.events.is_empty() && tier.announce_at <= now {
                TrackerRunState::Queued
            } else {
                TrackerRunState::Waiting
            };
            let scrape_state = if tier.scraping.is_some() {
                TrackerRunState::Active
            } else if tier.scrape_at.is_some() {
                TrackerRunState::Waiting
            } else {
                TrackerRunState::Inactive
            };
            for (index, tracker) in tier.trackers.iter().enumerate() {
                let url = Url::parse_tracker(&tracker.announce).ok();
                let front = index == 0;
                let c = counts.filter(|_| front);
                rows.push(TrackerRow {
                    id: tracker.id,
                    tier: key.tier as usize,
                    announce_url: tracker.announce.clone(),
                    scrape_url: tracker.scrape.clone().unwrap_or_default(),
                    host_and_port: url
                        .as_ref()
                        .map_or_else(String::new, |u| format!("{}:{}", u.host, u.port)),
                    sitename: url.map_or_else(String::new, |u| u.sitename),
                    backup: !front,
                    state: if front {
                        state
                    } else {
                        TrackerRunState::Inactive
                    },
                    next_at: (front && !tier.events.is_empty())
                        .then(|| self.to_unix(tier.announce_at)),
                    scrape_state: if front {
                        scrape_state
                    } else {
                        TrackerRunState::Inactive
                    },
                    next_scrape_at: front
                        .then_some(tier.scrape_at)
                        .flatten()
                        .map(|at| self.to_unix(at)),
                    seeders: narrow(c.and_then(|c| c.seeders)),
                    leechers: narrow(c.and_then(|c| c.leechers)),
                    downloads: narrow(c.and_then(|c| c.downloads)),
                    downloaders: narrow(c.and_then(|c| c.downloaders)),
                    last_announce: front.then(|| tier.last_announce.clone()).flatten(),
                });
            }
        }
        rows
    }

    /// Latest announce failure message of the first tier when every tier is failing.
    ///
    /// Returns `None` if no tiers exist, any tier has no result yet, or any tier succeeded.
    pub fn tracker_error(&self, hash: InfoHash) -> Option<&str> {
        let mut first = None;
        for (_, tier) in self.tiers_of(hash) {
            let error = tier.last_error.as_deref()?;
            first.get_or_insert(error);
        }
        first
    }

    /// Unix time a manual announce becomes allowed; 0 when no tier is running.
    pub fn manual_announce_time(&self, hash: InfoHash) -> i64 {
        self.tiers_of(hash)
            .filter(|(_, tier)| tier.running)
            .map(|(_, tier)| self.to_unix(tier.manual_at))
            .min()
            .unwrap_or(0)
    }

    pub(super) fn to_unix(&self, mono: i64) -> i64 {
        self.clock.map_or(mono, |(unix, now_mono)| {
            unix.saturating_add(mono.saturating_sub(now_mono))
        })
    }
}

pub(super) fn at(now: i64, after: u64) -> i64 {
    now.saturating_add(i64::try_from(after).unwrap_or(i64::MAX))
}

pub(super) fn round_scrape(when: i64) -> i64 {
    when.saturating_add((10 - when.rem_euclid(10)).rem_euclid(10))
}

impl Tier {
    pub(super) fn record_announce(&mut self, finished_at: i64, failure: Option<TrackerFailure>) {
        let started_at = self.announce_started_at.take().unwrap_or(finished_at);
        self.last_announce = Some(AnnounceAttemptInfo {
            started_at,
            finished_at,
            result: failure.map_or("Success", |f| f.kind.as_str()).to_owned(),
            succeeded: failure.is_none(),
            timed_out: failure.is_some_and(|f| f.kind == TrackerErrorKind::TimedOut),
            peers: None,
        });
    }
}

impl Announcer {
    /// Record how many peers the last successful announce of `tier` returned.
    pub fn note_announce_peers(&mut self, tier: &TierKey, peers: usize) {
        if let Some(last) = self
            .tiers
            .get_mut(tier)
            .and_then(|t| t.last_announce.as_mut())
        {
            last.peers = Some(u32::try_from(peers).unwrap_or(u32::MAX));
        }
    }
}

#[cfg(test)]
#[path = "stats_tests.rs"]
mod tests;
