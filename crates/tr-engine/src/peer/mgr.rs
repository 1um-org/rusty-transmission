//! Swarm peer registry, 200/50 caps, BEP 40 priority, blocklist, and dial pacing.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, ErrorKind};
use std::net::SocketAddr;

mod counts;
mod dial;
mod telemetry;
#[cfg(test)]
mod tests;

pub use counts::{PeerSourceCounts, StrikeMap, validate_peer_addr};
use counts::{addr_ok, has_ip};
pub use telemetry::PeerTelemetryDelta;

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
    pub fail_count: u8,
    timed_out: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SwarmState {
    pub peer_limit: usize,
    pub is_running: bool,
    pub is_done: bool,
    pub connected: BTreeMap<PeerConnectionId, PeerConnection>,
    pub candidates: BTreeMap<SocketAddr, Candidate>,
    pub ever_from: PeerSourceCounts,
    pub strikes: StrikeMap,
    dial_cursor: Option<SocketAddr>,
}

#[derive(Debug, Default)]
pub struct PeerManager {
    pub global_limit: usize,
    pub family_policy: FamilyPolicy,
    pub local_v4: Option<SocketAddr>,
    pub local_v6: Option<SocketAddr>,
    swarms: BTreeMap<TorrentId, SwarmState>,
    /// Ids of running swarms with `connected.len() < peer_limit`, so dial skips full swarms.
    need_peers: BTreeSet<TorrentId>,
    swarm_cursor: Option<TorrentId>,
    by_conn: BTreeMap<PeerConnectionId, TorrentId>,
    next_id: u64,
    tele: PeerTelemetryDelta,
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
    pub fn telemetry_mut(&mut self) -> &mut PeerTelemetryDelta {
        &mut self.tele
    }

    pub fn drain_telemetry(&mut self, out: &mut crate::stats::telemetry::Telemetry) {
        self.tele.drain_into(out, self.by_conn.len());
    }

    pub fn swarm(&self, tor: TorrentId) -> Option<&SwarmState> {
        self.swarms.get(&tor)
    }

    /// Ensures the swarm exists; a `Some` limit also replaces a live swarm's limit.
    pub fn register_torrent(&mut self, tor: TorrentId, limit: Option<usize>) {
        let s = self.swarms.entry(tor).or_insert_with(|| SwarmState {
            peer_limit: DEFAULT_TORRENT_PEER_LIMIT,
            ..SwarmState::default()
        });
        s.peer_limit = limit.unwrap_or(s.peer_limit);
        self.sync_need_peers(tor);
    }

    /// Removes a torrent and its connection index, preventing stale lookups (`UB-peer_mgr-001`).
    pub fn remove_torrent(&mut self, tor: TorrentId) -> Vec<PeerConnectionId> {
        self.need_peers.remove(&tor);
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
            let started = is_running && !s.is_running;
            (s.is_running, s.is_done) = (is_running, is_done);
            if started {
                self.reset_candidates(tor);
            }
            self.sync_need_peers(tor);
        }
    }

    /// Clears retry backoff (attempt time, fail count) for every candidate, keeping bans.
    pub fn reset_candidates(&mut self, tor: TorrentId) {
        for c in self
            .swarms
            .get_mut(&tor)
            .iter_mut()
            .flat_map(|s| s.candidates.values_mut())
        {
            (c.last_attempt_sec, c.fail_count, c.timed_out) = (0, 0, false);
        }
    }

    /// Validates `addr`, counting one blocklist hit when the blocklist is what refused it.
    fn validate(&mut self, addr: SocketAddr, bl: &Blocklist) -> Result<PeerAddr, EngineError> {
        let result = validate_peer_addr(addr, self.family_policy, bl);
        if matches!(&result, Err(EngineError::PrivacyBlocked(m)) if m == counts::BLOCKED_MSG) {
            self.tele.note_blocklist_hit();
        }
        result
    }

    pub fn add_candidate(
        &mut self,
        tor: TorrentId,
        addr: SocketAddr,
        source: PeerSource,
        bl: &Blocklist,
    ) -> Result<bool, EngineError> {
        let peer = self.validate(addr, bl)?;
        let priority = match peer.family() {
            IpFamily::V4 => self.local_v4,
            IpFamily::V6 => self.local_v6,
        }
        .map_or(0, |l| bep40_priority(l, addr));
        let s = self.swarm_mut(tor)?;
        if s.strikes.is_banned(addr.ip()) {
            return Ok(false);
        }
        if let Some(c) = s.candidates.get_mut(&addr) {
            (c.source, c.priority) = (source, priority);
            return Ok(false);
        }
        let cap = s.peer_limit.saturating_mul(if s.is_done { 1 } else { 3 });
        if s.candidates.len() >= cap {
            let worst = s
                .candidates
                .iter()
                .min_by_key(|(_, c)| (!c.banned, Reverse(c.fail_count), c.priority))
                .map(|(&a, c)| (a, c.banned, c.priority));
            let Some((wa, _, _)) = worst.filter(|&(_, banned, p)| banned || priority > p) else {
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
                fail_count: 0,
                timed_out: false,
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
        let peer = self.validate(addr, bl)?;
        let global_full = self.by_conn.len() >= self.global_limit;
        let id = PeerConnectionId(self.next_id);
        let s = self.swarm_mut(tor)?;
        if global_full || s.connected.len() >= s.peer_limit {
            return Err(io_err(ErrorKind::Other, "peer limit reached"));
        }
        if s.candidates.get(&addr).is_some_and(|c| c.banned) || s.strikes.is_banned(addr.ip()) {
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
        let src = if direction == PeerDirection::Inbound {
            PeerSource::Incoming
        } else {
            s.candidates
                .get(&peer.socket_addr())
                .map_or(PeerSource::Incoming, |c| c.source)
        };
        if let Some(c) = s.candidates.get_mut(&peer.socket_addr()) {
            (c.fail_count, c.timed_out) = (0, false);
        }
        s.ever_from.record(src);
        s.connected.insert(id, conn);
        let full = s.connected.len() >= s.peer_limit;
        self.next_id = id.0.saturating_add(1);
        self.by_conn.insert(id, tor);
        self.tele.record_accept(transport, src, self.by_conn.len());
        if full {
            self.need_peers.remove(&tor);
        }
        Ok(conn)
    }

    pub fn disconnect(&mut self, conn_id: PeerConnectionId) -> Option<PeerConnection> {
        let tor = self.by_conn.remove(&conn_id)?;
        let removed = self.swarms.get_mut(&tor)?.connected.remove(&conn_id)?;
        self.sync_need_peers(tor);
        Some(removed)
    }

    pub fn prune_blocked(&mut self, bl: &Blocklist) -> Vec<PeerConnectionId> {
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

    fn sync_need_peers(&mut self, tor: TorrentId) {
        let needs = self
            .swarms
            .get(&tor)
            .is_some_and(|s| s.is_running && s.connected.len() < s.peer_limit);
        if needs {
            self.need_peers.insert(tor);
        } else {
            self.need_peers.remove(&tor);
        }
    }

    fn swarm_mut(&mut self, tor: TorrentId) -> Result<&mut SwarmState, EngineError> {
        self.swarms
            .get_mut(&tor)
            .ok_or_else(|| io_err(ErrorKind::NotFound, "unknown torrent"))
    }
}

pub use super::bep40_priority;

fn io_err(kind: ErrorKind, msg: &str) -> EngineError {
    io::Error::new(kind, msg).into()
}
