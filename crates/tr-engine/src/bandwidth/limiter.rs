use std::collections::{BTreeSet, VecDeque};

use tr_codec::crypto::Xoshiro256;

use crate::seams::RngMode;

use super::{BandwidthTree, Direction, PeerKey, Priority, TorrentKey};

pub const BANDWIDTH_PERIOD_MS: u64 = 500;
pub const PHASE_ONE_BYTES: u64 = 3000;
const HISTORY_MS: i64 = 2000;
const HISTORY_BUCKETS: usize = 8;
const GRANULARITY_MS: i64 = HISTORY_MS / HISTORY_BUCKETS as i64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeerGrant {
    pub peer: PeerKey,
    pub priority: Priority,
    pub round: Priority,
    /// Initial ceiling. Shared budgets may shrink as other grants consume bytes.
    pub bytes: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BandwidthScope<'a> {
    Session,
    Group(&'a str),
    Torrent(TorrentKey),
    Peer(PeerKey),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rates {
    pub raw_bytes_per_second: u64,
    pub piece_bytes_per_second: u64,
}

#[derive(Clone, Debug, Default)]
struct History(VecDeque<(i64, u64)>);

impl History {
    fn add(&mut self, now_ms: i64, bytes: u64) {
        // A backward clock step would otherwise merge every later sample into one bucket.
        if self.0.back().is_some_and(|&(start, _)| now_ms < start) {
            self.0.clear();
        }
        if let Some((start, count)) = self.0.back_mut()
            && now_ms <= start.saturating_add(GRANULARITY_MS)
        {
            *count = count.saturating_add(bytes);
            return;
        }
        if self.0.len() == HISTORY_BUCKETS {
            self.0.pop_front();
        }
        self.0.push_back((now_ms, bytes));
    }

    fn speed(&self, now_ms: i64) -> u64 {
        self.0
            .iter()
            .rev()
            .take_while(|(start, _)| now_ms.saturating_sub(*start) < HISTORY_MS)
            .fold(0u64, |sum, (_, bytes)| sum.saturating_add(*bytes))
            / 2
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Band {
    left: Option<u64>,
    raw: History,
    piece: History,
}

impl Band {
    fn refill(&mut self, limit: Option<u64>, period_ms: u64) {
        self.left = limit.map(|speed| speed.saturating_mul(period_ms) / 1000);
    }

    fn clamp(&self, requested: u64) -> u64 {
        self.left.map_or(requested, |left| left.min(requested))
    }

    fn consume(&mut self, bytes: u64, piece: bool, now_ms: i64) {
        if piece {
            self.piece.add(now_ms, bytes);
        } else {
            self.raw.add(now_ms, bytes);
            if let Some(left) = &mut self.left {
                *left = left.saturating_sub(bytes);
            }
        }
    }

    fn reserve(&mut self, bytes: u64) {
        if let Some(left) = &mut self.left {
            *left = left.saturating_sub(bytes);
        }
    }

    fn rates(&self, now_ms: i64) -> Rates {
        Rates {
            raw_bytes_per_second: self.raw.speed(now_ms),
            piece_bytes_per_second: self.piece.speed(now_ms),
        }
    }
}

impl BandwidthTree {
    /// Refill one direction and produce independently shuffled high, normal and low rounds.
    /// The caller flushes protocol messages and runs the phase-one loop, rechecking live ceilings.
    pub fn allocate(
        &mut self,
        dir: Direction,
        period_ms: u64,
        rng: &mut RngMode,
    ) -> Vec<PeerGrant> {
        // `Some(0)` is an enabled zero limit (paused); only `None` means unlimited.
        let limit = self.session.get(dir);
        self.bands.get_mut(dir).refill(limit, period_ms);
        for group in &mut self.groups {
            let limit = group.limit(dir);
            group.bands.get_mut(dir).refill(limit, period_ms);
        }
        // Only torrents that currently own peers can grant bytes; skip the rest.
        let active: BTreeSet<TorrentKey> = self.peers.values().map(|node| node.torrent).collect();
        for key in &active {
            if let Some(node) = self.torrents.get_mut(key) {
                node.bands
                    .get_mut(dir)
                    .refill(node.config.limits.get(dir), period_ms);
            }
        }
        for node in self.peers.values_mut() {
            node.bands
                .get_mut(dir)
                .refill(node.config.limits.get(dir), period_ms);
        }

        let mut shuffle_rng = (self.peers.len() > 1)
            .then(|| rng.next_u64().ok())
            .flatten()
            .map(Xoshiro256::from_seed);
        // Ceilings are fixed within one allocation, so compute each peer's grant once.
        let carried: Vec<(PeerKey, Priority, u64)> = self
            .peers
            .iter()
            .filter_map(|(&peer, node)| {
                let torrent = self.torrents.get(&node.torrent)?;
                let priority = node.config.priority.min(torrent.priority);
                Some((peer, priority, self.clamp(peer, dir, u64::MAX)))
            })
            .collect();
        let mut grants = Vec::new();
        for round in [Priority::High, Priority::Normal, Priority::Low] {
            let first = grants.len();
            grants.extend(
                carried
                    .iter()
                    .filter(|&&(_, priority, _)| priority >= round)
                    .map(|&(peer, priority, bytes)| PeerGrant {
                        peer,
                        priority,
                        round,
                        bytes,
                    }),
            );
            if let (Some(bucket), Some(rng)) = (grants.get_mut(first..), &mut shuffle_rng) {
                shuffle(bucket, rng);
            }
        }
        grants
    }

    pub fn clamp(&self, peer: PeerKey, dir: Direction, requested: u64) -> u64 {
        let Some(peer) = self.peers.get(&peer) else {
            return 0;
        };
        let bytes = peer.bands.get(dir).clamp(requested);
        if !peer.config.honors_parent_limits.get(dir) {
            return bytes;
        }
        let Some(torrent) = self.torrents.get(&peer.torrent) else {
            return 0;
        };
        let bytes = torrent.bands.get(dir).clamp(bytes);
        if !torrent.config.honors_session_limits {
            return bytes;
        }
        let bytes = if let Some(group) = torrent.group.and_then(|index| self.groups.get(index)) {
            let bytes = group.bands.get(dir).clamp(bytes);
            if !group.honors_session_limits(dir) {
                return bytes;
            }
            bytes
        } else {
            bytes
        };
        self.bands.get(dir).clamp(bytes)
    }

    /// Raw traffic reduces the pulse budget. Piece traffic updates a separate rate history.
    /// Consumption reaches every ancestor even when a child bypasses that ancestor's cap.
    pub fn consume(&mut self, peer: PeerKey, dir: Direction, bytes: u64, piece: bool, now_ms: i64) {
        self.each_band(peer, dir, |band| band.consume(bytes, piece, now_ms));
    }

    /// Allocate, then reserve each grant against every ancestor so the pulse total stays under the cap.
    pub fn grant_pulse(
        &mut self,
        dir: Direction,
        period_ms: u64,
        rng: &mut RngMode,
    ) -> Vec<PeerGrant> {
        let mut grants = self.allocate(dir, period_ms, rng);
        for grant in &mut grants {
            grant.bytes = self.clamp(grant.peer, dir, grant.bytes);
            let bytes = grant.bytes;
            self.each_band(grant.peer, dir, |band| band.reserve(bytes));
        }
        grants
    }

    fn each_band(&mut self, peer: PeerKey, dir: Direction, mut f: impl FnMut(&mut Band)) {
        let Some(peer) = self.peers.get_mut(&peer) else {
            return;
        };
        f(peer.bands.get_mut(dir));
        if let Some(torrent) = self.torrents.get_mut(&peer.torrent) {
            f(torrent.bands.get_mut(dir));
            if let Some(group) = torrent.group.and_then(|index| self.groups.get_mut(index)) {
                f(group.bands.get_mut(dir));
            }
        }
        f(self.bands.get_mut(dir));
    }

    pub fn rates(&self, scope: BandwidthScope<'_>, dir: Direction, now_ms: i64) -> Option<Rates> {
        let bands = match scope {
            BandwidthScope::Session => &self.bands,
            BandwidthScope::Group(name) => &self.group(name)?.bands,
            BandwidthScope::Torrent(key) => &self.torrents.get(&key)?.bands,
            BandwidthScope::Peer(key) => &self.peers.get(&key)?.bands,
        };
        Some(bands.get(dir).rates(now_ms))
    }
}

fn shuffle(grants: &mut [PeerGrant], rng: &mut Xoshiro256) {
    for len in (2..=grants.len()).rev() {
        let swap_with = (rng.next_u64() % len as u64) as usize;
        grants.swap(swap_with, len - 1);
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod zero_limit_tests {
    use super::*;
    use crate::bandwidth::{Limits, PeerKey, TorrentBandwidth, TorrentKey};

    fn one_peer(session: Limits) -> BandwidthTree {
        let mut tree = BandwidthTree {
            session,
            ..Default::default()
        };
        tree.put_torrent(TorrentKey(1), TorrentBandwidth::default());
        assert!(tree.set_peer_torrent(PeerKey(1), TorrentKey(1)));
        tree
    }

    #[test]
    fn explicit_zero_session_limit_grants_nothing() {
        let mut tree = one_peer(Limits {
            download: Some(0),
            upload: None,
        });
        let grants = tree.grant_pulse(Direction::Download, 500, &mut RngMode::Seeded(1));
        assert!(!grants.is_empty());
        assert!(grants.iter().all(|grant| grant.bytes == 0));
        assert_eq!(tree.bands.get(Direction::Download).left, Some(0));
    }

    #[test]
    fn unset_session_limit_stays_unlimited() {
        let mut tree = one_peer(Limits::default());
        let grants = tree.grant_pulse(Direction::Download, 500, &mut RngMode::Seeded(1));
        assert!(grants.iter().all(|grant| grant.bytes == u64::MAX));
        assert_eq!(tree.bands.get(Direction::Download).left, None);
    }
}
