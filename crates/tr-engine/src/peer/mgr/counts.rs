//! Compact per-swarm bookkeeping: 14-byte source counters and a bounded IP strike/ban map.

use std::collections::BTreeMap;
use std::net::{IpAddr, SocketAddr};

use crate::discovery::blocklist::Blocklist;
use crate::error::EngineError;
use crate::net::FamilyPolicy;
use crate::peer::{PeerAddr, PeerSource};

use super::dial::{SEED_COOLDOWN_MIN_SEC, SEED_COOLDOWN_REPEAT_SEC};

pub const MAX_STRIKES: u8 = 5;
pub const STRIKE_MAP_CAP: usize = 1024;

static ALL_SOURCES: [PeerSource; 7] = [
    PeerSource::Incoming,
    PeerSource::Lpd,
    PeerSource::Tracker,
    PeerSource::Dht,
    PeerSource::Pex,
    PeerSource::Resume,
    PeerSource::Ltep,
];

/// How many peers connected per source (replaces a per-address map).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PeerSourceCounts([u16; 7]);

impl PeerSourceCounts {
    fn slot(src: PeerSource) -> usize {
        ALL_SOURCES.iter().position(|s| *s == src).unwrap_or(0)
    }

    pub fn record(&mut self, src: PeerSource) {
        if let Some(count) = self.0.get_mut(Self::slot(src)) {
            *count = count.saturating_add(1);
        }
    }

    pub fn count(&self, src: PeerSource) -> u16 {
        self.0.get(Self::slot(src)).copied().unwrap_or(0)
    }

    /// One entry per recorded connection, like iterating the old address map.
    pub fn values(&self) -> impl Iterator<Item = &'static PeerSource> + '_ {
        ALL_SOURCES
            .iter()
            .zip(self.0.iter())
            .flat_map(|(src, &n)| std::iter::repeat_n(src, usize::from(n)))
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Strike {
    pub count: u8,
    pub banned: bool,
}

#[derive(Debug, Clone, Default)]
pub struct StrikeMap(BTreeMap<IpAddr, Strike>);

impl StrikeMap {
    /// Records a strike; returns whether the IP is now banned.
    pub fn strike(&mut self, ip: IpAddr) -> bool {
        if !self.0.contains_key(&ip) && self.0.len() >= STRIKE_MAP_CAP {
            let victim = self.0.iter().find(|(_, s)| !s.banned).map(|(k, _)| *k);
            match victim {
                Some(key) => {
                    self.0.remove(&key);
                }
                None => return false,
            }
        }
        let entry = self.0.entry(ip).or_default();
        entry.count = entry.count.saturating_add(1);
        entry.banned |= entry.count >= MAX_STRIKES;
        entry.banned
    }

    pub fn is_banned(&self, ip: IpAddr) -> bool {
        self.0.get(&ip).is_some_and(|s| s.banned)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Redial hold for one redundant upload-only candidate on a complete swarm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SeedCooldown {
    /// End of the current hold.
    pub until: i64,
    /// Consecutive redundant drops; read through `hits_at`.
    hits: u8,
    /// End of the hold set by the last redundant drop; retries never move it.
    drop_until: i64,
    /// Dials picked since the last redundant drop.
    retries: u32,
    /// Latest retry: when it was picked, and the hold it replaced.
    undo: Option<(i64, i64)>,
}

impl SeedCooldown {
    pub fn new(until: i64, hits: u8) -> Self {
        Self {
            until,
            hits,
            drop_until: until,
            retries: 0,
            undo: None,
        }
    }

    /// Nothing was dialed or dropped for so long that the entry no longer means anything.
    pub fn stale(&self, now: i64) -> bool {
        now.saturating_sub(self.until) > SEED_COOLDOWN_REPEAT_SEC
    }

    /// Redundant drops recent enough to lengthen the next hold; retries do not refresh them.
    pub fn hits_at(&self, now: i64) -> u8 {
        if now.saturating_sub(self.drop_until) > SEED_COOLDOWN_REPEAT_SEC {
            0
        } else {
            self.hits
        }
    }

    /// Spends the hold on one dial and starts the next hold, so a remote that accepts and then
    /// closes (never reaching our own redundant drop) is not redialed at the transient-retry
    /// rate. The hold starts short and doubles per retry up to the repeat hold, so a peer that
    /// became useful waits at most that long, and the drop history still ages out. Returns
    /// whether a retry already followed the same drop.
    pub fn retry(&mut self, now: i64) -> bool {
        let repeat = self.retries > 0;
        let hold = (SEED_COOLDOWN_MIN_SEC << self.retries.min(3)).min(SEED_COOLDOWN_REPEAT_SEC);
        self.retries = self.retries.saturating_add(1);
        self.undo = Some((now, self.until));
        self.until = now.saturating_add(hold);
        repeat
    }

    /// Takes back a retry stamped `at` that was never dialed: the candidate is due again.
    /// Returns what `retry` returned, or `None` when `at` is not the latest retry.
    pub fn undo_retry(&mut self, at: i64) -> Option<bool> {
        let (_, until) = self.undo.take_if(|(stamp, _)| *stamp == at)?;
        self.retries = self.retries.saturating_sub(1);
        self.until = until;
        Some(self.retries > 0)
    }
}

pub(super) fn has_ip(s: &super::SwarmState, ip: IpAddr) -> bool {
    s.connected
        .values()
        .any(|c| c.addr.socket_addr().ip() == ip)
}
pub(super) fn addr_ok(addr: PeerAddr, policy: FamilyPolicy, bl: &Blocklist) -> bool {
    policy.allows(addr.family()) && !bl.is_blocked(addr.socket_addr().ip())
}

/// Message of the `PrivacyBlocked` error returned for a blocklisted peer.
pub(super) const BLOCKED_MSG: &str = "peer IP blocked";

pub fn validate_peer_addr(
    addr: SocketAddr,
    policy: FamilyPolicy,
    bl: &Blocklist,
) -> Result<PeerAddr, EngineError> {
    let peer = PeerAddr::new(addr)?.require_family(policy)?;
    if bl.is_blocked(peer.socket_addr().ip()) {
        return Err(EngineError::PrivacyBlocked(BLOCKED_MSG.into()));
    }
    Ok(peer)
}

#[cfg(test)]
mod seed_tests;
