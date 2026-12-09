//! Outbound dial selection (cursor-rotated, O(1) when the budget is zero) and strike handling.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::net::{IpAddr, SocketAddr};
use std::ops::Bound;

use super::{INBOUND_RESERVE_PCT, PeerManager, addr_ok, has_ip};
use crate::discovery::blocklist::Blocklist;
use crate::error::EngineError;
use crate::peer::PeerAddr;
use crate::torrent::TorrentId;

/// Max concurrent outbound dials to one IP per selection round.
pub const MAX_DIALS_PER_IP: usize = 4;
/// Max running swarms scanned per pulse; the cursor rotates over the rest.
const MAX_SWARMS_PER_PULSE: usize = 64;
/// Minimum retry cooldown after a timed-out or repeatedly failed outbound dial.
const FAILED_DIAL_RETRY_SEC: i64 = 30;
/// Consecutive non-timeout dial failures before escalating to `FAILED_DIAL_RETRY_SEC`.
const REPEATED_FAIL_COOLDOWN_COUNT: u8 = 3;

impl PeerManager {
    /// Records a misbehaviour strike; returns `true` once the IP is banned.
    pub fn strike_peer(&mut self, tor: TorrentId, ip: IpAddr) -> Result<bool, EngineError> {
        let s = self.swarm_mut(tor)?;
        let banned = s.strikes.strike(ip);
        if banned {
            for c in s.candidates.values_mut() {
                if c.addr.socket_addr().ip() == ip {
                    c.banned = true;
                }
            }
        }
        Ok(banned)
    }

    pub fn record_dial_failure(&mut self, tor: TorrentId, addr: SocketAddr) {
        if let Some(c) = self
            .swarms
            .get_mut(&tor)
            .and_then(|s| s.candidates.get_mut(&addr))
        {
            c.fail_count = c.fail_count.saturating_add(1);
        }
    }

    pub fn record_dial_timeout(&mut self, tor: TorrentId, addr: SocketAddr, now_sec: i64) {
        if let Some(c) = self
            .swarms
            .get_mut(&tor)
            .and_then(|s| s.candidates.get_mut(&addr))
        {
            c.fail_count = c.fail_count.saturating_add(1);
            c.last_attempt_sec = now_sec;
            c.timed_out = true;
        }
    }

    pub fn undo_dial_attempt(&mut self, tor: TorrentId, addr: SocketAddr, stamped_sec: i64) {
        if let Some(c) = self
            .swarms
            .get_mut(&tor)
            .and_then(|s| s.candidates.get_mut(&addr))
            && c.last_attempt_sec == stamped_sec
        {
            c.last_attempt_sec = 0;
        }
    }

    pub fn next_dial_candidates(
        &mut self,
        now_sec: i64,
        max_dials: usize,
        min_retry_sec: i64,
        bl: &Blocklist,
    ) -> Vec<(TorrentId, PeerAddr, u32)> {
        self.next_dial_candidates_excluding(now_sec, max_dials, min_retry_sec, bl, |_, _| false)
    }

    pub fn next_dial_candidates_excluding(
        &mut self,
        now_sec: i64,
        max_dials: usize,
        min_retry_sec: i64,
        bl: &Blocklist,
        mut exclude: impl FnMut(TorrentId, SocketAddr) -> bool,
    ) -> Vec<(TorrentId, PeerAddr, u32)> {
        let cap = (self.global_limit * INBOUND_RESERVE_PCT) / 100;
        let budget = max_dials.min(cap.saturating_sub(self.by_conn.len()));
        if budget == 0 || self.need_peers.is_empty() {
            return Vec::new();
        }
        let scan = budget.saturating_mul(8).max(16);
        let policy = self.family_policy;
        let mut scored = Vec::new();
        let sw_start = self.swarm_cursor;
        let sw_after = sw_start.map_or(Bound::Unbounded, Bound::Excluded);
        let visit = (self.need_peers.range((sw_after, Bound::Unbounded)))
            .chain(
                sw_start
                    .into_iter()
                    .flat_map(|c| self.need_peers.range(..=c)),
            )
            .take(MAX_SWARMS_PER_PULSE);
        let mut sw_last = sw_start;
        for &tor in visit {
            sw_last = Some(tor);
            let Some(s) = self.swarms.get_mut(&tor) else {
                continue;
            };
            if !s.is_running || s.connected.len() >= s.peer_limit {
                continue;
            }
            let start = s.dial_cursor;
            let after = start.map_or(Bound::Unbounded, Bound::Excluded);
            let rotated = s
                .candidates
                .range((after, Bound::Unbounded))
                .chain(start.into_iter().flat_map(|c| s.candidates.range(..=c)));
            let (mut last, mut found) = (None, 0usize);
            for (&a, c) in rotated {
                last = Some(a);
                let retry = if c.timed_out || c.fail_count >= REPEATED_FAIL_COOLDOWN_COUNT {
                    min_retry_sec.max(FAILED_DIAL_RETRY_SEC)
                } else {
                    min_retry_sec
                };
                if !c.banned
                    && !exclude(tor, a)
                    && (c.last_attempt_sec == 0
                        || now_sec.saturating_sub(c.last_attempt_sec) >= retry)
                    && addr_ok(c.addr, policy, bl)
                    && !has_ip(s, c.addr.socket_addr().ip())
                {
                    scored.push((c.last_attempt_sec, Reverse(c.priority), tor, c.addr));
                    found += 1;
                    if found >= scan {
                        break;
                    }
                }
            }
            s.dial_cursor = last;
        }
        self.swarm_cursor = sw_last;
        scored.sort_unstable();
        let mut picked = Vec::with_capacity(budget);
        let mut used = BTreeMap::<TorrentId, usize>::new();
        let mut per_ip = BTreeMap::<IpAddr, usize>::new();
        for (_, Reverse(pri), tor, addr) in scored {
            if picked.len() >= budget {
                break;
            }
            let ip = addr.socket_addr().ip();
            if per_ip.get(&ip).copied().unwrap_or(0) >= MAX_DIALS_PER_IP {
                continue;
            }
            let count = used.entry(tor).or_default();
            if let Some(s) = self.swarms.get_mut(&tor)
                && s.connected.len() + *count < s.peer_limit
            {
                if let Some(c) = s.candidates.get_mut(&addr.socket_addr()) {
                    c.last_attempt_sec = now_sec;
                }
                *count += 1;
                *per_ip.entry(ip).or_default() += 1;
                picked.push((tor, addr, pri));
            }
        }
        picked
    }

    /// When the global or torrent cap is hit, drop the longest-idle peer (>= `min_idle_ms`)
    /// from `idle_ms` scores (scoped to `tor` when only `tor`'s per-torrent limit is hit).
    pub fn evict_unproductive_peer(
        &mut self,
        tor: TorrentId,
        idle_ms: &[(crate::peer::PeerConnectionId, u64)],
        min_idle_ms: u64,
    ) -> Option<crate::peer::PeerConnectionId> {
        let global = self.by_conn.len() >= self.global_limit;
        let local = self.swarms.get(&tor);
        if !global && !local.is_some_and(|s| s.connected.len() >= s.peer_limit) {
            return None;
        }
        let &(id, _) = idle_ms
            .iter()
            .filter(|(id, idle)| {
                *idle >= min_idle_ms
                    && if global {
                        self.by_conn.contains_key(id)
                    } else {
                        local.is_some_and(|s| s.connected.contains_key(id))
                    }
            })
            .max_by_key(|(_, idle)| *idle)?;
        self.disconnect(id).map(|_| id)
    }

    pub fn has_connected_ip(&self, tor: TorrentId, ip: IpAddr) -> bool {
        self.swarms.get(&tor).is_some_and(|s| has_ip(s, ip))
    }

    pub fn prune_blocked(&mut self, bl: &Blocklist) -> Vec<crate::peer::PeerConnectionId> {
        let (policy, by_conn, mut drop_ids) = (self.family_policy, &mut self.by_conn, Vec::new());
        let need_peers = &mut self.need_peers;
        for (&tor, s) in &mut self.swarms {
            s.candidates.retain(|_, c| addr_ok(c.addr, policy, bl));
            s.connected.retain(|id, c| {
                let keep = addr_ok(c.addr, policy, bl);
                if !keep {
                    by_conn.remove(id);
                    drop_ids.push(*id);
                }
                keep
            });
            if s.is_running && s.connected.len() < s.peer_limit {
                need_peers.insert(tor);
            } else {
                need_peers.remove(&tor);
            }
        }
        drop_ids
    }
}
