//! Outbound dial selection, stepped failure backoff, and per-torrent seed-to-seed cooldown.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::net::{IpAddr, SocketAddr};
use std::ops::Bound;

use super::{Candidate, INBOUND_RESERVE_PCT, PeerManager, SwarmState, addr_ok, has_ip};
use crate::discovery::blocklist::Blocklist;
use crate::error::EngineError;
use crate::peer::{PeerAddr, PeerConnectionId, PeerDirection};
use crate::torrent::TorrentId;

pub const MAX_DIALS_PER_IP: usize = 4;
const MAX_SWARMS_PER_PULSE: usize = 64;
const DIAL_BACKOFF_STEPS_SEC: [i64; 5] = [10, 60, 5 * 60, 15 * 60, 60 * 60];
const REPEATED_FAIL_COOLDOWN_COUNT: u8 = 3;
pub const SEED_COOLDOWN_MIN_SEC: i64 = 5 * 60;
pub const SEED_COOLDOWN_MAX_SEC: i64 = 15 * 60;
pub const SEED_COOLDOWN_REPEAT_SEC: i64 = 30 * 60;
const SEED_COOLDOWN_CAP: usize = 512;

/// `(until_sec, hits, retried_at)` for one redundant upload-only candidate on a complete swarm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SeedCooldown(i64, u8, Option<i64>);

fn dial_retry_sec(min_retry: i64, fail_count: u8, timed_out: bool) -> i64 {
    let min_fails = if timed_out {
        1
    } else {
        REPEATED_FAIL_COOLDOWN_COUNT
    };
    let Some(idx) = fail_count.checked_sub(min_fails) else {
        return min_retry;
    };
    let sec = DIAL_BACKOFF_STEPS_SEC
        .get(usize::from(idx))
        .copied()
        .unwrap_or(60 * 60);
    min_retry.max(sec)
}

fn rotated_set<K: Ord + Copy>(m: &BTreeSet<K>, s: Option<K>) -> impl Iterator<Item = &K> {
    let after = s.map_or(Bound::Unbounded, Bound::Excluded);
    m.range((after, Bound::Unbounded))
        .chain(s.into_iter().flat_map(move |c| m.range(..=c)))
}

fn rotated<K: Ord + Copy, V>(m: &BTreeMap<K, V>, s: Option<K>) -> impl Iterator<Item = (&K, &V)> {
    let after = s.map_or(Bound::Unbounded, Bound::Excluded);
    m.range((after, Bound::Unbounded))
        .chain(s.into_iter().flat_map(move |c| m.range(..=c)))
}

fn cand_mut(
    s: &mut BTreeMap<TorrentId, SwarmState>,
    t: TorrentId,
    a: SocketAddr,
) -> Option<&mut Candidate> {
    s.get_mut(&t)?.candidates.get_mut(&a)
}

impl PeerManager {
    pub fn strike_peer(&mut self, tor: TorrentId, ip: IpAddr) -> Result<bool, EngineError> {
        let s = self.swarm_mut(tor)?;
        let banned = s.strikes.strike(ip);
        if banned {
            s.candidates
                .values_mut()
                .for_each(|c| c.banned |= c.addr.socket_addr().ip() == ip);
        }
        Ok(banned)
    }

    pub fn record_dial_failure(&mut self, tor: TorrentId, addr: SocketAddr) {
        if let Some(c) = cand_mut(&mut self.swarms, tor, addr) {
            c.fail_count = c.fail_count.saturating_add(1);
        }
    }

    pub fn record_dial_timeout(&mut self, tor: TorrentId, addr: SocketAddr, now_sec: i64) {
        if let Some(c) = cand_mut(&mut self.swarms, tor, addr) {
            (c.fail_count, c.last_attempt_sec, c.timed_out) =
                (c.fail_count.saturating_add(1), now_sec, true);
        }
    }

    pub fn undo_dial_attempt(&mut self, tor: TorrentId, addr: SocketAddr, stamped_sec: i64) {
        let Some(s) = self.swarms.get_mut(&tor) else {
            return;
        };
        if let Some(c) = s.candidates.get_mut(&addr)
            && c.last_attempt_sec == stamped_sec
        {
            c.last_attempt_sec = 0;
        }
        if let Some(cd) = s.seed_cooldowns.get_mut(&addr)
            && cd.2 == Some(stamped_sec)
        {
            cd.2 = None;
            self.tele.undo_retry_after_redundant_seed();
        }
    }

    pub fn note_redundant_seed(
        &mut self,
        tor: TorrentId,
        addr: SocketAddr,
        dir: PeerDirection,
        now: i64,
    ) {
        self.tele.note_redundant_seed_disconnect();
        let Some(s) = self.swarms.get_mut(&tor).filter(|s| s.is_done) else {
            return;
        };
        if dir == PeerDirection::Inbound && !s.candidates.contains_key(&addr) {
            return;
        }
        s.seed_cooldowns
            .retain(|_, cd| now.saturating_sub(cd.0) <= SEED_COOLDOWN_REPEAT_SEC);
        if s.seed_cooldowns.len() >= SEED_COOLDOWN_CAP
            && !s.seed_cooldowns.contains_key(&addr)
            && let Some((&old, _)) = s.seed_cooldowns.iter().min_by_key(|(_, cd)| cd.0)
        {
            s.seed_cooldowns.remove(&old);
        }
        let hits = s
            .seed_cooldowns
            .get(&addr)
            .map_or(0u8, |cd| cd.1)
            .saturating_add(1);
        let ip = match addr.ip() {
            IpAddr::V4(v4) => u64::from(u32::from_be_bytes(v4.octets())),
            IpAddr::V6(v6) => u128::from_be_bytes(v6.octets()) as u64,
        };
        let h = tor.0.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ u64::from(addr.port()) ^ ip;
        let span = (SEED_COOLDOWN_MAX_SEC - SEED_COOLDOWN_MIN_SEC + 1) as u64;
        let init = SEED_COOLDOWN_MIN_SEC + (h % span) as i64;
        let wait = if hits == 1 {
            init
        } else {
            SEED_COOLDOWN_REPEAT_SEC
        };
        s.seed_cooldowns
            .insert(addr, SeedCooldown(now.saturating_add(wait), hits, None));
    }

    pub fn clear_seed_cooldowns(&mut self, tor: TorrentId) {
        if let Some(s) = self.swarms.get_mut(&tor) {
            s.seed_cooldowns.clear();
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
        let (scan, policy, mut scored) = (
            budget.saturating_mul(8).max(16),
            self.family_policy,
            Vec::new(),
        );
        let sw_start = self.swarm_cursor;
        let mut sw_last = sw_start;
        for &tor in rotated_set(&self.need_peers, sw_start).take(MAX_SWARMS_PER_PULSE) {
            sw_last = Some(tor);
            let Some(s) = self.swarms.get_mut(&tor) else {
                continue;
            };
            if !s.is_running || s.connected.len() >= s.peer_limit {
                continue;
            }
            let (mut last, mut found) = (None, 0usize);
            for (&a, c) in rotated(&s.candidates, s.dial_cursor) {
                last = Some(a);
                let retry = dial_retry_sec(min_retry_sec, c.fail_count, c.timed_out);
                let cooled = s.seed_cooldowns.get(&a).is_some_and(|cd| now_sec < cd.0);
                let due =
                    c.last_attempt_sec == 0 || now_sec.saturating_sub(c.last_attempt_sec) >= retry;
                let ok =
                    !c.banned && !cooled && due && !exclude(tor, a) && addr_ok(c.addr, policy, bl);
                if ok && !has_ip(s, a.ip()) {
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
        let (mut picked, mut used, mut per_ip) =
            (Vec::with_capacity(budget), BTreeMap::new(), BTreeMap::new());
        for (_, Reverse(pri), tor, addr) in scored {
            if picked.len() >= budget {
                break;
            }
            let (sock, ip) = (addr.socket_addr(), addr.socket_addr().ip());
            if per_ip.get(&ip).copied().unwrap_or(0) >= MAX_DIALS_PER_IP {
                continue;
            }
            let count = used.entry(tor).or_insert(0usize);
            if let Some(s) = self.swarms.get_mut(&tor)
                && s.connected.len() + *count < s.peer_limit
            {
                if let Some(c) = s.candidates.get_mut(&sock) {
                    c.last_attempt_sec = now_sec;
                }
                if s.seed_cooldowns
                    .get(&sock)
                    .is_some_and(|cd| now_sec.saturating_sub(cd.0) > SEED_COOLDOWN_REPEAT_SEC)
                {
                    s.seed_cooldowns.remove(&sock);
                } else if let Some(cd) = s.seed_cooldowns.get_mut(&sock) {
                    cd.2 = Some(now_sec);
                    self.tele.note_retry_after_redundant_seed();
                }
                *count += 1;
                *per_ip.entry(ip).or_insert(0usize) += 1;
                picked.push((tor, addr, pri));
            }
        }
        picked
    }

    pub fn evict_unproductive_peer(
        &mut self,
        tor: TorrentId,
        idle_ms: &[(PeerConnectionId, u64)],
        min_idle_ms: u64,
    ) -> Option<PeerConnectionId> {
        let global = self.by_conn.len() >= self.global_limit;
        let local = self.swarms.get(&tor);
        if !global && !local.is_some_and(|s| s.connected.len() >= s.peer_limit) {
            return None;
        }
        let eligible = |id: &PeerConnectionId| {
            (global && self.by_conn.contains_key(id))
                || (!global && local.is_some_and(|s| s.connected.contains_key(id)))
        };
        let &(id, _) = idle_ms
            .iter()
            .filter(|(id, ms)| *ms >= min_idle_ms && eligible(id))
            .max_by_key(|(_, ms)| *ms)?;
        self.disconnect(id)
            .inspect(|_| self.tele.note_eviction())
            .map(|_| id)
    }

    pub fn has_connected_ip(&self, tor: TorrentId, ip: IpAddr) -> bool {
        self.swarms.get(&tor).is_some_and(|s| has_ip(s, ip))
    }

    pub fn prune_blocked(&mut self, bl: &Blocklist) -> Vec<PeerConnectionId> {
        let (policy, by_conn, need, mut drop_ids) = (
            self.family_policy,
            &mut self.by_conn,
            &mut self.need_peers,
            Vec::new(),
        );
        for (&tor, s) in &mut self.swarms {
            s.candidates.retain(|_, c| addr_ok(c.addr, policy, bl));
            s.connected.retain(|id, c| {
                let keep = addr_ok(c.addr, policy, bl);
                (!keep).then(|| {
                    by_conn.remove(id);
                    drop_ids.push(*id);
                });
                keep
            });
            let _ = match s.is_running && s.connected.len() < s.peer_limit {
                true => need.insert(tor),
                false => need.remove(&tor),
            };
        }
        drop_ids
    }
}
