use std::collections::{BTreeMap, BTreeSet};
use tr_codec::crypto::Xoshiro256;

use crate::seams::RngMode;

mod webseed;
pub(crate) use webseed::WebseedReservation;

#[cfg(test)]
use super::HISTORY_BUCKETS;
use super::{
    BandwidthScope, BandwidthTree, Direction, History, PeerGrant, PeerKey, Priority, Rates,
    TorrentKey,
};

#[derive(Clone, Debug, Default)]
pub(super) struct Band {
    left: Option<u64>,
    webseed_debt: u64,
    raw: History,
    piece: History,
}

impl Band {
    fn refill(&mut self, limit: Option<u64>, period_ms: u64) {
        if limit.is_none() {
            self.webseed_debt = 0;
        }
        self.left = limit.map(|speed| {
            let tokens = speed.saturating_mul(period_ms) / 1000;
            let paid = tokens.min(self.webseed_debt);
            self.webseed_debt -= paid;
            tokens - paid
        });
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

    fn webseed_capacity(&self, limit: Option<u64>, burst: u64) -> u64 {
        limit.map_or(u64::MAX, |_| {
            self.left
                .unwrap_or(0)
                .saturating_add(burst.saturating_sub(self.webseed_debt))
        })
    }

    fn reserve_webseed(&mut self, bytes: u64, limited: bool) -> u64 {
        if limited {
            let left = self.left.get_or_insert(0);
            let borrowed = bytes.saturating_sub(*left);
            self.webseed_debt = self.webseed_debt.saturating_add(borrowed);
            *left = left.saturating_sub(bytes);
            borrowed
        } else {
            0
        }
    }

    fn refund_webseed(&mut self, reserved: u64, used: u64, borrowed: u64) {
        if let Some(left) = &mut self.left {
            let refund = reserved.saturating_sub(used);
            let repay = refund.min(borrowed).min(self.webseed_debt);
            self.webseed_debt = self.webseed_debt.saturating_sub(repay);
            *left = left.saturating_add(refund.saturating_sub(repay));
        }
    }

    fn rates(&self, now_ms: i64) -> Rates {
        Rates {
            raw_bytes_per_second: self.raw.speed(now_ms),
            piece_bytes_per_second: self.piece.speed(now_ms),
        }
    }
}

#[derive(Clone, Copy)]
struct Honored(PeerKey, Option<TorrentKey>, Option<usize>, bool);

impl BandwidthTree {
    /// Refill one direction across session, groups, active torrents, and peers.
    pub fn refill(&mut self, dir: Direction, period_ms: u64) {
        self.bands
            .get_mut(dir)
            .refill(self.session.get(dir), period_ms);
        for group in &mut self.groups {
            let limit = group.limit(dir);
            group.bands.get_mut(dir).refill(limit, period_ms);
        }
        // Webseed traffic has no peer key, so configured torrent bands also refill.
        let active: BTreeSet<TorrentKey> = self.torrents.keys().copied().collect();
        for key in &active {
            if let Some(node) = self.torrents.get_mut(key) {
                let lim = node.config.limits.get(dir);
                node.bands.get_mut(dir).refill(lim, period_ms);
            }
        }
        for node in self.peers.values_mut() {
            let lim = node.config.limits.get(dir);
            node.bands.get_mut(dir).refill(lim, period_ms);
        }
    }

    pub fn clamp(&self, peer: PeerKey, dir: Direction, requested: u64) -> u64 {
        self.honored(peer, dir)
            .map_or(0, |scope| self.clamp_scope(dir, scope, requested))
    }

    fn clamp_scope(&self, dir: Direction, scope: Honored, requested: u64) -> u64 {
        let p = self.peers.get(&scope.0);
        let mut bytes = p.map_or(0, |n| n.bands.get(dir).clamp(requested));
        if let Some(key) = scope.1 {
            let t = self.torrents.get(&key);
            bytes = t.map_or(0, |n| n.bands.get(dir).clamp(bytes));
        }
        if let Some(group) = scope.2.and_then(|i| self.groups.get(i)) {
            bytes = group.bands.get(dir).clamp(bytes);
        }
        if scope.3 {
            bytes = self.bands.get(dir).clamp(bytes);
        }
        bytes
    }

    /// Raw traffic reduces the pulse budget. Piece traffic updates a separate rate history.
    /// Consumption reaches every ancestor even when a child bypasses that ancestor's cap.
    pub fn consume(&mut self, peer: PeerKey, dir: Direction, bytes: u64, piece: bool, now_ms: i64) {
        self.each_band(peer, dir, |band| band.consume(bytes, piece, now_ms));
    }

    /// Refill one direction and distribute fair, priority-weighted grants across deduped rounds.
    pub fn grant_pulse(
        &mut self,
        dir: Direction,
        period_ms: u64,
        rng: &mut RngMode,
    ) -> Vec<PeerGrant> {
        if self.peers.is_empty() {
            return Vec::new();
        }
        self.refill(dir, period_ms);
        let seed = (self.peers.len() > 1)
            .then(|| rng.next_u64().ok())
            .flatten();
        let mut shuffle_rng = seed.map(Xoshiro256::from_seed);
        let mut items: Vec<(PeerGrant, Honored)> = Vec::with_capacity(self.peers.len());
        for round in [Priority::High, Priority::Normal, Priority::Low] {
            let first = items.len();
            items.extend(self.peers.iter().filter_map(|(&peer, node)| {
                let torrent = self.torrents.get(&node.torrent)?;
                let priority = node.config.priority.min(torrent.priority);
                if priority != round {
                    return None;
                }
                let scope = self.honored(peer, dir)?;
                let uncapped = self.clamp_scope(dir, scope, u64::MAX) == u64::MAX;
                let bytes = if uncapped { u64::MAX } else { 0 };
                let grant = PeerGrant {
                    peer,
                    priority,
                    round,
                    bytes,
                };
                Some((grant, scope))
            }));
            if let (Some(bucket), Some(rng)) = (items.get_mut(first..), &mut shuffle_rng) {
                shuffle(bucket, rng);
            }
        }
        for _ in 0..8 {
            if !self.water_fill_pass(dir, &mut items) {
                break;
            }
        }
        for (grant, scope) in &mut items {
            if grant.bytes != u64::MAX && self.clamp_scope(dir, *scope, 1) >= 1 {
                grant.bytes = grant.bytes.saturating_add(1);
                self.reserve_scope(dir, *scope, 1);
            }
        }
        items.into_iter().map(|(grant, _)| grant).collect()
    }

    fn water_fill_pass(&mut self, dir: Direction, items: &mut [(PeerGrant, Honored)]) -> bool {
        let mut s_weight = 0u64;
        let mut g_stats = Vec::with_capacity(self.groups.len());
        g_stats.extend(self.groups.iter().map(|g| (g.bands.get(dir).left, 0u64)));
        let mut t_stats = BTreeMap::<TorrentKey, (Option<u64>, u64)>::new();
        let mut active = false;
        for (grant, scope) in items.iter() {
            if grant.bytes == u64::MAX || self.clamp_scope(dir, *scope, 1) == 0 {
                continue;
            }
            active = true;
            let w = grant.priority.weight();
            if scope.3 {
                s_weight = s_weight.saturating_add(w);
            }
            if let Some((_, gw)) = scope.2.and_then(|i| g_stats.get_mut(i)) {
                *gw = gw.saturating_add(w);
            }
            if let Some(key) = scope.1 {
                let left = self.torrents.get(&key).and_then(|t| t.bands.get(dir).left);
                t_stats.entry(key).or_insert((left, 0)).1 += w;
            }
        }
        if !active {
            return false;
        }
        let s_left = self.bands.get(dir).left;
        let mut any_added = false;
        for (grant, scope) in items.iter_mut() {
            if grant.bytes == u64::MAX {
                continue;
            }
            let w = grant.priority.weight();
            let peer_left = self.peers.get(&scope.0).and_then(|n| n.bands.get(dir).left);
            let mut share = peer_left.unwrap_or(u64::MAX);
            if let Some(&(left, tw)) = scope.1.and_then(|k| t_stats.get(&k)) {
                share = cap_share(share, left, w, tw);
            }
            if let Some(&(left, gw)) = scope.2.and_then(|i| g_stats.get(i)) {
                share = cap_share(share, left, w, gw);
            }
            if scope.3 {
                share = cap_share(share, s_left, w, s_weight);
            }
            let add = self.clamp_scope(dir, *scope, share);
            if add > 0 {
                grant.bytes = grant.bytes.saturating_add(add);
                self.reserve_scope(dir, *scope, add);
                any_added = true;
            }
        }
        any_added
    }

    fn honored(&self, peer: PeerKey, dir: Direction) -> Option<Honored> {
        let p = self.peers.get(&peer)?;
        if !p.config.honors_parent_limits.get(dir) {
            return Some(Honored(peer, None, None, false));
        }
        let t = self.torrents.get(&p.torrent)?;
        if !t.config.honors_session_limits {
            return Some(Honored(peer, Some(p.torrent), None, false));
        }
        let session = t.group.is_none_or(|i| {
            self.groups
                .get(i)
                .is_none_or(|g| g.honors_session_limits(dir))
        });
        Some(Honored(peer, Some(p.torrent), t.group, session))
    }

    fn reserve_scope(&mut self, dir: Direction, scope: Honored, bytes: u64) {
        if let Some(n) = self.peers.get_mut(&scope.0) {
            n.bands.get_mut(dir).reserve(bytes);
        }
        if let Some(n) = scope.1.and_then(|k| self.torrents.get_mut(&k)) {
            n.bands.get_mut(dir).reserve(bytes);
        }
        if let Some(g) = scope.2.and_then(|i| self.groups.get_mut(i)) {
            g.bands.get_mut(dir).reserve(bytes);
        }
        if scope.3 {
            self.bands.get_mut(dir).reserve(bytes);
        }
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

fn cap_share(share: u64, left: Option<u64>, weight: u64, total: u64) -> u64 {
    left.filter(|_| total > 0).map_or(share, |l| {
        share.min(((u128::from(l) * u128::from(weight)) / u128::from(total)) as u64)
    })
}

fn shuffle<T>(items: &mut [T], rng: &mut Xoshiro256) {
    for len in (2..=items.len()).rev() {
        let swap_with = (rng.next_u64() % len as u64) as usize;
        items.swap(swap_with, len - 1);
    }
}
#[cfg(test)]
mod tests;
