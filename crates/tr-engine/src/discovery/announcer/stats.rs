//! Read-only tracker projections for `torrent_get` rows.

use tr_codec::InfoHash;
use tr_codec::url::Url;

use super::{Announcer, TierKey};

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
    pub seeders: Option<u32>,
    pub leechers: Option<u32>,
    pub downloads: Option<u32>,
    pub downloaders: Option<u32>,
}

impl Announcer {
    /// Per-tracker stats for every tier of `hash`; the first tracker of a tier carries its counts.
    pub fn tracker_stats(&self, hash: InfoHash) -> Vec<TrackerRow> {
        let mut rows = Vec::new();
        for key in self.keys_of(hash) {
            let Some(tier) = self.tiers.get(&key) else {
                continue;
            };
            let counts = self.counts(key);
            let narrow = |v: Option<u64>| v.and_then(|n| u32::try_from(n).ok());
            let state = if tier.announcing.is_some() {
                TrackerRunState::Active
            } else if !tier.events.is_empty() {
                TrackerRunState::Queued
            } else if tier.running {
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
        self.keys_of(hash)
            .into_iter()
            .filter_map(|key| self.tiers.get(&key)?.last_error.as_deref())
            .next()
    }

    /// Unix time a manual announce becomes allowed; 0 when no tier is running.
    pub fn manual_announce_time(&self, hash: InfoHash) -> i64 {
        self.keys_of(hash)
            .into_iter()
            .filter_map(|key: TierKey| self.tiers.get(&key).filter(|t| t.running))
            .map(|tier| self.to_unix(tier.manual_at))
            .min()
            .unwrap_or(0)
    }

    fn to_unix(&self, mono: i64) -> i64 {
        self.clock.map_or(mono, |(unix, now_mono)| {
            unix.saturating_add(mono.saturating_sub(now_mono))
        })
    }
}
