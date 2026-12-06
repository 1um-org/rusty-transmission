use std::collections::BTreeSet;

use super::{AnnounceEntry, MAX_ANNOUNCE_ENTRIES};
use crate::url::Url;

type EndpointKey = (String, String, u16, String, String);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AnnounceList {
    trackers: Vec<AnnounceEntry>,
}

impl AnnounceList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_tiers(tiers: &[Vec<String>]) -> Self {
        let mut list = Self::new();
        let mut seen = BTreeSet::new();
        for (tier_idx, urls) in tiers.iter().enumerate() {
            let tier = u32::try_from(tier_idx).unwrap_or(u32::MAX);
            for url in urls {
                if list.trackers.len() >= MAX_ANNOUNCE_ENTRIES {
                    return list;
                }
                let Ok(p) = Url::parse_endpoint(url) else {
                    continue;
                };
                if !seen.insert(endpoint_key(&p)) {
                    continue;
                }
                let id = u32::try_from(list.trackers.len()).unwrap_or(u32::MAX);
                list.trackers.push(AnnounceEntry {
                    announce: url.clone(),
                    scrape: super::announce_to_scrape(url),
                    tier,
                    id,
                });
            }
        }
        list
    }

    pub fn push(&mut self, entry: AnnounceEntry) {
        self.trackers.push(entry);
    }

    pub fn entries(&self) -> &[AnnounceEntry] {
        &self.trackers
    }
    pub fn len(&self) -> usize {
        self.trackers.len()
    }
    pub fn is_empty(&self) -> bool {
        self.trackers.is_empty()
    }
    pub fn next_tier(&self) -> u32 {
        self.trackers.last().map_or(0, |t| t.tier.saturating_add(1))
    }

    pub fn add(&mut self, announce_url: &str, tier: u32) -> bool {
        let Ok(parsed) = Url::parse_endpoint(announce_url) else {
            return false;
        };
        if parsed.host.is_empty() || !matches!(parsed.scheme.as_str(), "http" | "https" | "udp") {
            return false;
        }
        if self.trackers.len() >= MAX_ANNOUNCE_ENTRIES {
            return false;
        }
        let key = endpoint_key(&parsed);
        let sibling = (parsed.host.clone(), parsed.path.clone());

        let mut effective_tier = tier;
        for t in &self.trackers {
            if let Ok(p) = Url::parse_endpoint(&t.announce) {
                if endpoint_key(&p) == key {
                    return false;
                }
                if effective_tier == tier && (p.host, p.path) == sibling {
                    effective_tier = t.tier;
                }
            }
        }

        let next_id = self
            .trackers
            .iter()
            .map(|t| t.id.saturating_add(1))
            .max()
            .unwrap_or(0);

        let entry = AnnounceEntry {
            announce: announce_url.to_owned(),
            scrape: super::announce_to_scrape(announce_url),
            tier: effective_tier,
            id: next_id,
        };
        let pos = self
            .trackers
            .partition_point(|t| (t.tier, &t.announce) < (entry.tier, &entry.announce));
        self.trackers.insert(pos, entry);
        true
    }
}

fn endpoint_key(p: &Url) -> EndpointKey {
    (
        p.scheme.clone(),
        p.host.clone(),
        p.port,
        p.path.clone(),
        p.query.clone(),
    )
}
