use crate::seams::RngMode;
use std::collections::BTreeMap;
use tr_codec::crypto::Xoshiro256;

mod band;
mod webseed;
pub(super) use band::Band;
use band::{cap_share, shuffle};
pub(crate) use webseed::WebseedReservation;

#[cfg(test)]
use super::HISTORY_BUCKETS;
use super::{
    BandwidthScope, BandwidthTree, Direction, History, PeerGrant, PeerKey, Priority, Rates,
    TorrentKey,
};

#[derive(Clone, Copy)]
struct Honored(Option<PeerKey>, Option<TorrentKey>, Option<usize>, bool);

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
        for node in self.torrents.values_mut() {
            let lim = node.config.limits.get(dir);
            node.bands.get_mut(dir).refill(lim, period_ms);
            if dir == Direction::Download {
                node.webseed_allowance = 0;
                node.webseed_epoch = node.webseed_epoch.wrapping_add(1);
            }
        }
        for node in self.peers.values_mut() {
            let lim = node.config.limits.get(dir);
            node.bands.get_mut(dir).refill(lim, period_ms);
        }
    }

    pub fn clamp(&self, peer: PeerKey, dir: Direction, requested: u64) -> u64 {
        self.peers
            .get(&peer)
            .and_then(|p| self.honored_slot(Some(peer), p.torrent, dir))
            .map_or(0, |scope| self.clamp_scope(dir, scope, requested))
    }

    fn clamp_scope(&self, dir: Direction, scope: Honored, requested: u64) -> u64 {
        let mut bytes = match scope.0 {
            Some(peer) => self
                .peers
                .get(&peer)
                .map_or(0, |n| n.bands.get(dir).clamp(requested)),
            None => requested,
        };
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
        if !self.has_active_limit(dir) {
            return self.unlimited_grants();
        }
        self.refill(dir, period_ms);
        let has_ws = dir == Direction::Download && self.has_webseed_torrents();
        if self.peers.is_empty() && !has_ws {
            return Vec::new();
        }
        let seed = (self.peers.len() + usize::from(has_ws) > 1)
            .then(|| rng.next_u64().ok())
            .flatten();
        let mut shuffle_rng = seed.map(Xoshiro256::from_seed);
        let mut items = Vec::with_capacity(self.peers.len());
        let push = |items: &mut Vec<(PeerGrant, Honored)>, peer, round, s: Option<Honored>| {
            if let Some(s) = s {
                let bytes = if self.clamp_scope(dir, s, u64::MAX) == u64::MAX {
                    u64::MAX
                } else {
                    0
                };
                items.push((
                    PeerGrant {
                        peer,
                        priority: round,
                        round,
                        bytes,
                    },
                    s,
                ));
            }
        };
        for round in [Priority::High, Priority::Normal, Priority::Low] {
            let first = items.len();
            for (&peer, node) in &self.peers {
                if self
                    .torrents
                    .get(&node.torrent)
                    .is_some_and(|t| node.config.priority.min(t.priority) == round)
                {
                    push(
                        &mut items,
                        peer,
                        round,
                        self.honored_slot(Some(peer), node.torrent, dir),
                    );
                }
            }
            if has_ws {
                for (&key, node) in &self.torrents {
                    if node.webseed && node.priority == round {
                        push(
                            &mut items,
                            PeerKey(key.0),
                            round,
                            self.honored_slot(None, key, dir),
                        );
                    }
                }
            }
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
        let mut out = Vec::with_capacity(self.peers.len());
        for (grant, scope) in items {
            if scope.0.is_some() {
                out.push(grant);
            } else if let Some(key) = scope.1
                && grant.bytes != u64::MAX
                && let Some(t) = self.torrents.get_mut(&key)
            {
                t.webseed_allowance = grant.bytes;
            }
        }
        out
    }

    fn water_fill_pass(&mut self, dir: Direction, items: &mut [(PeerGrant, Honored)]) -> bool {
        let mut s_weight = 0u64;
        let mut g_stats: Vec<_> = self
            .groups
            .iter()
            .map(|g| (g.bands.get(dir).left, 0u64))
            .collect();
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
            let p_left = scope
                .0
                .and_then(|p| self.peers.get(&p))
                .and_then(|n| n.bands.get(dir).left);
            let mut share = p_left.unwrap_or(u64::MAX);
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

    fn honored_slot(
        &self,
        peer: Option<PeerKey>,
        key: TorrentKey,
        dir: Direction,
    ) -> Option<Honored> {
        if let Some(p) = peer.and_then(|id| self.peers.get(&id))
            && !p.config.honors_parent_limits.get(dir)
        {
            return Some(Honored(peer, None, None, false));
        }
        let t = self.torrents.get(&key)?;
        if !t.config.honors_session_limits {
            return Some(Honored(peer, Some(key), None, false));
        }
        let session = t.group.is_none_or(|i| {
            self.groups
                .get(i)
                .is_none_or(|g| g.honors_session_limits(dir))
        });
        Some(Honored(peer, Some(key), t.group, session))
    }

    fn reserve_scope(&mut self, dir: Direction, scope: Honored, bytes: u64) {
        if let Some(n) = scope.0.and_then(|p| self.peers.get_mut(&p)) {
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
}
#[cfg(test)]
mod tests;
