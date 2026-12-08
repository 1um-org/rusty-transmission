//! Compact per-swarm bookkeeping: 14-byte source counters and a bounded IP strike/ban map.

use std::collections::BTreeMap;
use std::net::{IpAddr, SocketAddr};

use crate::discovery::blocklist::Blocklist;
use crate::error::EngineError;
use crate::net::FamilyPolicy;
use crate::peer::{PeerAddr, PeerSource};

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
