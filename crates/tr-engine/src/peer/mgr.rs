//! Swarm peer registry, 200/50 caps, BEP 40 priority, blocklist, and dial pacing.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::io::{self, ErrorKind};
use std::net::{IpAddr, SocketAddr};

use tr_codec::crypto::crc32c;

use crate::discovery::blocklist::Blocklist;
use crate::error::EngineError;
use crate::net::{FamilyPolicy, IpFamily};
use crate::peer::{
    PeerAddr, PeerConnection, PeerConnectionId, PeerDirection, PeerSource, TransportKind,
};
use crate::torrent::TorrentId;

pub const DEFAULT_GLOBAL_PEER_LIMIT: usize = 200;
pub const DEFAULT_TORRENT_PEER_LIMIT: usize = 50;
pub const MAX_DIALS_PER_PULSE: usize = 10;
const INBOUND_RESERVE_PCT: usize = 95;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub addr: PeerAddr,
    pub source: PeerSource,
    pub priority: u32,
    pub last_attempt_sec: i64,
    pub banned: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SwarmState {
    pub peer_limit: usize,
    pub is_running: bool,
    pub is_done: bool,
    pub connected: BTreeMap<PeerConnectionId, PeerConnection>,
    pub candidates: BTreeMap<SocketAddr, Candidate>,
}

#[derive(Debug, Default)]
pub struct PeerManager {
    pub global_limit: usize,
    pub family_policy: FamilyPolicy,
    pub local_v4: Option<SocketAddr>,
    pub local_v6: Option<SocketAddr>,
    swarms: BTreeMap<TorrentId, SwarmState>,
    by_conn: BTreeMap<PeerConnectionId, TorrentId>,
    next_id: u64,
}

impl PeerManager {
    pub fn new(global_limit: usize, family_policy: FamilyPolicy) -> Self {
        Self {
            global_limit,
            family_policy,
            ..Self::default()
        }
    }

    pub fn total_connected(&self) -> usize {
        self.by_conn.len()
    }
    pub fn swarm(&self, tor: TorrentId) -> Option<&SwarmState> {
        self.swarms.get(&tor)
    }

    pub fn register_torrent(&mut self, tor: TorrentId, limit: Option<usize>) {
        self.swarms.entry(tor).or_insert_with(|| SwarmState {
            peer_limit: limit.unwrap_or(DEFAULT_TORRENT_PEER_LIMIT),
            ..SwarmState::default()
        });
    }

    /// Removes a torrent and its connection index, preventing stale lookups (`UB-peer_mgr-001`).
    pub fn remove_torrent(&mut self, tor: TorrentId) -> Vec<PeerConnectionId> {
        self.swarms.remove(&tor).map_or_else(Vec::new, |swarm| {
            swarm
                .connected
                .into_keys()
                .inspect(|id| {
                    self.by_conn.remove(id);
                })
                .collect()
        })
    }

    pub fn set_torrent_state(&mut self, tor: TorrentId, is_running: bool, is_done: bool) {
        if let Some(s) = self.swarms.get_mut(&tor) {
            (s.is_running, s.is_done) = (is_running, is_done);
        }
    }

    pub fn add_candidate(
        &mut self,
        tor: TorrentId,
        addr: SocketAddr,
        source: PeerSource,
        bl: &Blocklist,
    ) -> Result<bool, EngineError> {
        let peer = validate_peer_addr(addr, self.family_policy, bl)?;
        let priority = match peer.family() {
            IpFamily::V4 => self.local_v4,
            IpFamily::V6 => self.local_v6,
        }
        .map_or(0, |l| bep40_priority(l, addr));
        let s = self.swarm_mut(tor)?;
        if let Some(c) = s.candidates.get_mut(&addr) {
            (c.source, c.priority) = (source, priority);
            return Ok(false);
        }
        let cap = s.peer_limit.saturating_mul(if s.is_done { 1 } else { 3 });
        if s.candidates.len() >= cap {
            let worst = s
                .candidates
                .iter()
                .min_by_key(|(_, c)| (c.banned, c.priority));
            let Some((&wa, _)) = worst.filter(|(_, c)| priority > c.priority) else {
                return Ok(false);
            };
            s.candidates.remove(&wa);
        }
        s.candidates.insert(
            addr,
            Candidate {
                addr: peer,
                source,
                priority,
                last_attempt_sec: 0,
                banned: false,
            },
        );
        Ok(true)
    }

    pub fn accept_connection(
        &mut self,
        tor: TorrentId,
        addr: SocketAddr,
        transport: TransportKind,
        direction: PeerDirection,
        bl: &Blocklist,
    ) -> Result<PeerConnection, EngineError> {
        let peer = validate_peer_addr(addr, self.family_policy, bl)?;
        let global_full = self.by_conn.len() >= self.global_limit;
        let id = PeerConnectionId(self.next_id);
        let s = self.swarm_mut(tor)?;
        if global_full || s.connected.len() >= s.peer_limit {
            return Err(io_err(ErrorKind::Other, "peer limit reached"));
        }
        if s.candidates.get(&addr).is_some_and(|c| c.banned) {
            return Err(EngineError::PrivacyBlocked("peer banned".into()));
        }
        if has_ip(s, peer.socket_addr().ip()) {
            return Err(io_err(ErrorKind::AlreadyExists, "duplicate IP"));
        }
        let conn = PeerConnection {
            id,
            torrent: tor,
            addr: peer,
            transport,
            direction,
        };
        s.connected.insert(id, conn);
        self.next_id = id.0.saturating_add(1);
        self.by_conn.insert(id, tor);
        Ok(conn)
    }

    pub fn disconnect(&mut self, conn_id: PeerConnectionId) -> Option<PeerConnection> {
        let tor = self.by_conn.remove(&conn_id)?;
        self.swarms.get_mut(&tor)?.connected.remove(&conn_id)
    }

    pub fn next_dial_candidates(
        &mut self,
        now_sec: i64,
        max_dials: usize,
        min_retry_sec: i64,
        bl: &Blocklist,
    ) -> Vec<(TorrentId, PeerAddr, u32)> {
        let cap = (self.global_limit * INBOUND_RESERVE_PCT) / 100;
        let budget = max_dials.min(cap.saturating_sub(self.by_conn.len()));
        let mut scored = Vec::new();
        for (&tor, s) in &self.swarms {
            if !s.is_running || s.connected.len() >= s.peer_limit {
                continue;
            }
            for c in s.candidates.values() {
                if !c.banned
                    && (c.last_attempt_sec == 0 || now_sec - c.last_attempt_sec >= min_retry_sec)
                    && addr_ok(c.addr, self.family_policy, bl)
                    && !has_ip(s, c.addr.socket_addr().ip())
                {
                    scored.push((c.last_attempt_sec, Reverse(c.priority), tor, c.addr));
                }
            }
        }
        scored.sort_unstable();
        let mut picked = Vec::with_capacity(budget);
        let mut used = BTreeMap::<TorrentId, usize>::new();
        for (_, Reverse(pri), tor, addr) in scored {
            if picked.len() >= budget {
                break;
            }
            let count = used.entry(tor).or_default();
            if let Some(s) = self.swarms.get_mut(&tor)
                && s.connected.len() + *count < s.peer_limit
            {
                if let Some(c) = s.candidates.get_mut(&addr.socket_addr()) {
                    c.last_attempt_sec = now_sec;
                }
                *count += 1;
                picked.push((tor, addr, pri));
            }
        }
        picked
    }

    pub fn prune_blocked(&mut self, bl: &Blocklist) -> Vec<PeerConnectionId> {
        let (policy, by_conn, mut drop_ids) = (self.family_policy, &mut self.by_conn, Vec::new());
        for s in self.swarms.values_mut() {
            s.candidates.retain(|_, c| addr_ok(c.addr, policy, bl));
            s.connected.retain(|id, c| {
                let keep = addr_ok(c.addr, policy, bl);
                if !keep {
                    by_conn.remove(id);
                    drop_ids.push(*id);
                }
                keep
            });
        }
        drop_ids
    }

    fn swarm_mut(&mut self, tor: TorrentId) -> Result<&mut SwarmState, EngineError> {
        self.swarms
            .get_mut(&tor)
            .ok_or_else(|| io_err(ErrorKind::NotFound, "unknown torrent"))
    }
}

fn has_ip(s: &SwarmState, ip: IpAddr) -> bool {
    s.connected
        .values()
        .any(|c| c.addr.socket_addr().ip() == ip)
}
fn addr_ok(addr: PeerAddr, policy: FamilyPolicy, bl: &Blocklist) -> bool {
    policy.allows(addr.family()) && !bl.is_blocked(addr.socket_addr().ip())
}

pub fn validate_peer_addr(
    addr: SocketAddr,
    policy: FamilyPolicy,
    bl: &Blocklist,
) -> Result<PeerAddr, EngineError> {
    let peer = PeerAddr::new(addr)?.require_family(policy)?;
    if bl.is_blocked(peer.socket_addr().ip()) {
        return Err(EngineError::PrivacyBlocked("peer IP blocked".into()));
    }
    Ok(peer)
}

/// BEP 40 canonical peer priority (`crc32c` over masked sorted IP pair, or port pair on equal IP).
pub fn bep40_priority(local: SocketAddr, remote: SocketAddr) -> u32 {
    match (local.ip(), remote.ip()) {
        (a, b) if a == b => {
            let (a, b) = (local.port(), remote.port());
            let (lo, hi) = (a.min(b), a.max(b));
            crc32c(&[(lo >> 8) as u8, lo as u8, (hi >> 8) as u8, hi as u8])
        }
        (IpAddr::V4(a), IpAddr::V4(b)) => masked_crc(&a.octets(), &b.octets(), 2),
        (IpAddr::V6(a), IpAddr::V6(b)) => masked_crc(&a.octets(), &b.octets(), 6),
        _ => 0,
    }
}

fn masked_crc(a: &[u8], b: &[u8], base: usize) -> u32 {
    let (first, second) = if a <= b { (a, b) } else { (b, a) };
    let start = first
        .iter()
        .zip(second)
        .position(|(x, y)| x != y)
        .map_or(first.len(), |m| base.max(m + 1));
    let (mut buf, n) = ([0u8; 32], first.len());
    for (i, (&x, &y)) in first.iter().zip(second).enumerate() {
        let mask = if i >= start { 0x55 } else { 0xff };
        if let Some(d) = buf.get_mut(i) {
            *d = x & mask;
        }
        if let Some(d) = buf.get_mut(n + i) {
            *d = y & mask;
        }
    }
    buf.get(..n * 2).map_or(0, crc32c)
}

fn io_err(kind: ErrorKind, msg: &str) -> EngineError {
    io::Error::new(kind, msg).into()
}
