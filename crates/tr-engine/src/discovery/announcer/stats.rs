//! Read-only tracker projections for `torrent_get` rows.

use tr_codec::InfoHash;
use tr_codec::url::Url;

use crate::torrent::peers_stats::TrackerAttempt;

use super::{Announcer, Tier, TierKey};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TrackerRunState {
    Inactive,
    Waiting,
    Queued,
    Active,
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
    pub last_announce: Option<TrackerAttempt>,
    pub scrape_state: TrackerRunState,
    pub next_scrape_at: Option<i64>,
    pub last_scrape: Option<TrackerAttempt>,
    pub seeders: Option<u32>,
    pub leechers: Option<u32>,
    pub downloads: Option<u32>,
    pub downloaders: Option<u32>,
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

    /// Per-tracker stats for every tier of `hash`; the first tracker of a tier carries its counts.
    pub fn tracker_stats(&self, hash: InfoHash) -> Vec<TrackerRow> {
        let mut rows = Vec::new();
        let narrow = |v: Option<u64>| v.and_then(|n| u32::try_from(n).ok());
        for (&key, tier) in self.tiers_of(hash) {
            let counts = self.counts(key);
            let state = if tier.announcing.is_some() {
                TrackerRunState::Active
            } else if !tier.events.is_empty() {
                TrackerRunState::Queued
            } else if tier.running {
                TrackerRunState::Waiting
            } else {
                TrackerRunState::Inactive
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
                    last_announce: None,
                    scrape_state: if front {
                        scrape_state
                    } else {
                        TrackerRunState::Inactive
                    },
                    next_scrape_at: front
                        .then_some(tier.scrape_at)
                        .flatten()
                        .map(|at| self.to_unix(at)),
                    last_scrape: None,
                    seeders: narrow(c.and_then(|c| c.seeders)),
                    leechers: narrow(c.and_then(|c| c.leechers)),
                    downloads: narrow(c.and_then(|c| c.downloads)),
                    downloaders: narrow(c.and_then(|c| c.downloaders)),
                });
            }
        }
        rows
    }

    /// Latest announce failure message of the first failing tier.
    pub fn tracker_error(&self, hash: InfoHash) -> Option<&str> {
        self.tiers_of(hash)
            .find_map(|(_, tier)| tier.last_error.as_deref())
    }

    /// Unix time a manual announce becomes allowed; 0 when no tier is running.
    pub fn manual_announce_time(&self, hash: InfoHash) -> i64 {
        self.tiers_of(hash)
            .filter(|(_, tier)| tier.running)
            .map(|(_, tier)| self.to_unix(tier.manual_at))
            .min()
            .unwrap_or(0)
    }

    fn to_unix(&self, mono: i64) -> i64 {
        self.clock.map_or(mono, |(unix, now_mono)| {
            unix.saturating_add(mono.saturating_sub(now_mono))
        })
    }
}
