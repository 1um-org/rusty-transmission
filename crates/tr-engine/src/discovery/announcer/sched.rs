//! Due-set scheduling: ordered `(deadline, tier)` index, monotonic clock, active-scaled budget.

use tr_codec::InfoHash;
use tr_codec::metainfo::AnnounceList;

use super::{
    AnnounceEvent, Announcer, DueAnnounce, DueScrape, MAX_ANNOUNCES_PER_TICK, MAX_MULTISCRAPE,
    MAX_SCRAPES_PER_TICK, Tier, TierKey, Upkeep,
};

const MAX_BUDGET: usize = 500;

/// The identity being given up, and the tracker that knows it.
pub(super) struct Retiring {
    identity: ([u8; 20], u32),
    url: String,
    token: Option<String>,
    tracker_id: u32,
}

impl Tier {
    fn retiring_for(&self, event: AnnounceEvent) -> Option<&Retiring> {
        self.retiring
            .as_ref()
            .filter(|_| event == AnnounceEvent::Stopped)
    }

    /// Where the announce in flight was sent.
    pub(super) fn in_flight_url(&self) -> Option<&str> {
        let retiring = self.announcing.and_then(|(_, e)| self.retiring_for(e));
        retiring
            .map(|r| r.url.as_str())
            .or_else(|| self.trackers.front().map(|t| t.announce.as_str()))
    }

    /// Takes the next event and addresses it.
    fn dispatch(&mut self, at: TierKey, sequence: u64) -> Option<DueAnnounce> {
        let event = *self.events.front()?;
        let (url, tracker_id, tracker_token, retired) = match self.retiring_for(event) {
            Some(r) => (
                r.url.clone(),
                r.tracker_id,
                r.token.clone(),
                Some(r.identity),
            ),
            None => {
                let t = self.trackers.front()?;
                (t.announce.clone(), t.id, t.token.clone(), None)
            }
        };
        self.events.pop_front();
        self.announcing = Some((sequence, event));
        Some(DueAnnounce {
            tier: at,
            bytes: self.bytes,
            tracker_id,
            event,
            url,
            tracker_token,
            retired,
            sequence,
        })
    }
}

impl Announcer {
    /// Monotonic seconds: a backwards wall-clock step never rewinds deadlines or freezes them.
    pub(super) fn mono(&mut self, now: i64) -> i64 {
        let mono = match self.clock {
            None => now,
            Some((last, mono)) => mono.saturating_add(now.saturating_sub(last).max(0)),
        };
        self.clock = Some((now, mono));
        mono
    }

    pub(super) fn keys_of(&self, hash: InfoHash) -> Vec<TierKey> {
        let lo = TierKey {
            info_hash: hash,
            tier: 0,
        };
        let hi = TierKey {
            info_hash: hash,
            tier: u32::MAX,
        };
        self.tiers.range(lo..=hi).map(|(&key, _)| key).collect()
    }

    pub(super) fn reindex(&mut self, key: TierKey) {
        let Some(tier) = self.tiers.get_mut(&key) else {
            return;
        };
        let new = tier.due_at();
        if tier.due_key != new {
            if let Some(old) = tier.due_key {
                self.due.remove(&(old, key));
            }
            if let Some(at) = new {
                self.due.insert((at, key));
            }
            tier.due_key = new;
        }
    }

    /// Like [`Self::register`], and queues a best-effort `stopped` under `identity`, the one the
    /// torrent is giving up. Each tier sends it to the tracker it was using before the
    /// replacement. Queue the `started` for the new identity afterwards.
    pub fn register_retiring(
        &mut self,
        hash: InfoHash,
        trackers: &AnnounceList,
        identity: ([u8; 20], u32),
        now: i64,
    ) {
        let old: Vec<_> = self
            .keys_of(hash)
            .into_iter()
            .filter_map(|tier| {
                let tracker = self.tiers.get(&tier)?.trackers.front()?;
                let retiring = Retiring {
                    identity,
                    url: tracker.announce.clone(),
                    token: tracker.token.clone(),
                    tracker_id: tracker.id,
                };
                Some((tier, retiring))
            })
            .collect();
        self.register(hash, trackers, now);
        let now = self.mono(now);
        for (at, retiring) in old {
            let tier = self.tiers.entry(at).or_default();
            tier.retiring = Some(retiring);
            tier.enqueue(AnnounceEvent::Stopped, now);
            self.reindex(at);
        }
    }

    pub fn remove(&mut self, hash: InfoHash) {
        for key in self.keys_of(hash) {
            if let Some(tier) = self.tiers.remove(&key)
                && let Some(at) = tier.due_key
            {
                self.due.remove(&(at, key));
            }
        }
        if !self.scrape_limits.is_empty() {
            self.scrape_limits.retain(|url, _| {
                self.tiers.values().any(|tier| {
                    tier.trackers
                        .iter()
                        .any(|tracker| tracker.scrape.as_ref() == Some(url))
                })
            });
        }
    }

    fn announce_budget(&self) -> usize {
        MAX_ANNOUNCES_PER_TICK
            .max(self.tiers.len() / 50)
            .min(MAX_BUDGET)
    }

    pub fn is_announcing(&self, request: &DueAnnounce) -> bool {
        self.tiers
            .get(&request.tier)
            .and_then(|tier| tier.announcing)
            == Some((request.sequence, request.event))
    }

    pub fn tick(&mut self, now: i64) -> Upkeep {
        let now = self.mono(now);
        let mut batch = Upkeep::default();
        let floor = TierKey {
            info_hash: InfoHash::from_bytes([0; 20]),
            tier: 0,
        };
        let keys: Vec<TierKey> = self
            .due
            .range(..(now.saturating_add(1), floor))
            .map(|&(_, key)| key)
            .collect();
        let mut eligible = Vec::new();
        for &key in &keys {
            let Some(tier) = self.tiers.get_mut(&key) else {
                continue;
            };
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
        let budget = self.announce_budget();
        let started_at = self.to_unix(now);
        for (_, key) in eligible.into_iter().take(budget) {
            let sequence = self.sequence.wrapping_add(1);
            if let Some(tier) = self.tiers.get_mut(&key)
                && let Some(request) = tier.dispatch(key, sequence)
            {
                self.sequence = sequence;
                tier.announce_started_at = Some(started_at);
                log::debug!("Announcing to {}", request.log_name());
                batch.announces.push(request);
            }
        }
        for key in keys {
            self.reindex(key);
        }
        batch
    }
}

impl super::DueScrape {
    pub fn log_name(&self) -> String {
        super::tracker_log_name(&self.url)
    }

    pub fn group_id(&self) -> String {
        super::tracker_group_id(&self.url)
    }
}
