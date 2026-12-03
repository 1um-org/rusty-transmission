use std::collections::{BTreeMap, BTreeSet};

use super::{AnnounceEntry, MAX_ANNOUNCE_ENTRIES};
use crate::url::Url;

type EndpointKey = (String, String, u16, String, String);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AnnounceList {
    trackers: Vec<AnnounceEntry>,
    seen: BTreeSet<EndpointKey>,
    siblings: BTreeMap<(String, String), u32>,
    next_id: u32,
}

impl AnnounceList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_tiers(tiers: &[Vec<String>]) -> Self {
        let mut list = Self::new();
        for (tier_idx, urls) in tiers.iter().enumerate() {
            let tier = u32::try_from(tier_idx).unwrap_or(u32::MAX);
            for url in urls {
                if list.trackers.len() >= MAX_ANNOUNCE_ENTRIES {
                    return list;
                }
                if let Ok(p) = Url::parse(url)
                    && list.seen.contains(&endpoint_key(&p))
                {
                    continue;
                }
                let id = u32::try_from(list.trackers.len()).unwrap_or(u32::MAX);
                list.push(AnnounceEntry {
                    announce: url.clone(),
                    scrape: None,
                    tier,
                    id,
                });
            }
        }
        list
    }

    pub fn push(&mut self, entry: AnnounceEntry) {
        if let Ok(p) = Url::parse(&entry.announce) {
            self.siblings
                .entry((p.host.clone(), p.path.clone()))
                .or_insert(entry.tier);
            self.seen.insert(endpoint_key(&p));
        }
        self.next_id = self.next_id.max(entry.id.saturating_add(1));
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
        let Ok(parsed) = Url::parse_tracker(announce_url) else {
            return false;
        };
        if self.trackers.len() >= MAX_ANNOUNCE_ENTRIES {
            return false;
        }
        let key = endpoint_key(&parsed);
        if self.seen.contains(&key) {
            return false;
        }
        let sibling = (parsed.host.clone(), parsed.path.clone());
        let entry = AnnounceEntry {
            announce: announce_url.to_owned(),
            scrape: super::announce_to_scrape(announce_url),
            tier: self.siblings.get(&sibling).copied().unwrap_or(tier),
            id: self.next_id,
        };
        self.siblings.entry(sibling).or_insert(entry.tier);
        self.seen.insert(key);
        self.next_id = self.next_id.max(entry.id.saturating_add(1));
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
