//! Swarm peer registry, 200/50 caps, BEP 40 priority, blocklist, and dial pacing.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, ErrorKind};
use std::{cmp::Reverse, fmt, net::SocketAddr};

use tokio::sync::mpsc;

mod counts;
mod dial;
mod telemetry;
#[cfg(test)]
mod tests;

pub use super::bep40_priority;
use counts::SeedCooldown;
pub use counts::{PeerSourceCounts, StrikeMap, validate_peer_addr};
use counts::{addr_ok, has_ip};
pub use dial::{SEED_COOLDOWN_MAX_SEC, SEED_COOLDOWN_MIN_SEC, SEED_COOLDOWN_REPEAT_SEC};
pub use telemetry::{DialOutcome, PeerTelemetryDelta};

use crate::discovery::blocklist::Blocklist;
use crate::error::EngineError;
use crate::net::{FamilyPolicy, IpFamily};
use crate::peer::handshake::mse::{DhPool, HandshakeFeedback};
use crate::peer::{
    PeerAddr, PeerConnection, PeerConnectionId, PeerDirection, PeerSource, TransportKind,
};
use crate::stats::telemetry::{PreAdmissionRejectReason, RedialReason};
use crate::torrent::TorrentId;

pub const DEFAULT_GLOBAL_PEER_LIMIT: usize = 200;
pub const DEFAULT_TORRENT_PEER_LIMIT: usize = 50;
pub const MAX_DIALS_PER_PULSE: usize = 10;
const INBOUND_RESERVE_PCT: usize = 95;

/// `(dh_pool, utp_prefs, feedback_tx, feedback_rx)` owned by the session peer manager.
pub struct HandshakeAux(
    pub DhPool,
    pub BTreeMap<SocketAddr, (u8, bool, i64, i64)>,
    pub mpsc::Sender<HandshakeFeedback>,
    pub mpsc::Receiver<HandshakeFeedback>,
);
impl Default for HandshakeAux {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel(256);
        Self(DhPool::default(), BTreeMap::new(), tx, rx)
    }
}
impl fmt::Debug for HandshakeAux {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HandshakeAux")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub addr: PeerAddr,
    pub source: PeerSource,
    pub priority: u32,
    pub last_attempt_sec: i64,
    pub banned: bool,
    pub fail_count: u8,
    pub utp_capable: Option<bool>,
    timed_out: bool,
    last_redial: Option<(i64, RedialReason)>,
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
    seed_cooldowns: BTreeMap<SocketAddr, SeedCooldown>,
    short_session_backoff: BTreeMap<SocketAddr, (u8, Option<i64>)>,
}

#[derive(Debug, Default)]
pub struct PeerManager {
    pub global_limit: usize,
    pub family_policy: FamilyPolicy,
    pub local_v4: Option<SocketAddr>,
    pub local_v6: Option<SocketAddr>,
    swarms: BTreeMap<TorrentId, SwarmState>,
    need_peers: BTreeSet<TorrentId>,
    swarm_cursor: Option<TorrentId>,
    by_conn: BTreeMap<PeerConnectionId, TorrentId>,
    next_id: u64,
    last_now_sec: Option<i64>,
    tele: PeerTelemetryDelta,
    pub hs_aux: HandshakeAux,
}

impl PeerManager {
    pub fn new(global_limit: usize, family_policy: FamilyPolicy) -> Self {
        Self {
            global_limit,
            family_policy,
            ..Self::default()
        }
    }
    pub fn continue_connection_ids(&mut self, old: &Self) {
        self.next_id = old.next_id;
    }
    pub fn total_connected(&self) -> usize {
        self.by_conn.len()
    }
    pub fn telemetry_mut(&mut self) -> &mut PeerTelemetryDelta {
        &mut self.tele
    }
    pub fn note_pre_admission_reject(&mut self, reason: PreAdmissionRejectReason) {
        self.tele.record_pre_admission_reject(reason);
    }
    pub fn set_candidate_utp_capable(&mut self, tor: TorrentId, addr: SocketAddr, utp: bool) {
        if let Some(c) = self
            .swarms
            .get_mut(&tor)
            .and_then(|s| s.candidates.get_mut(&addr))
        {
            c.utp_capable = Some(utp);
        }
    }
    pub fn candidate_utp_capable(&self, tor: TorrentId, addr: SocketAddr) -> Option<bool> {
        self.swarms
            .get(&tor)
            .and_then(|s| s.candidates.get(&addr))
            .and_then(|c| c.utp_capable)
    }
    pub fn swarm(&self, tor: TorrentId) -> Option<&SwarmState> {
        self.swarms.get(&tor)
    }

    pub fn register_torrent(&mut self, tor: TorrentId, limit: Option<usize>) {
        let s = self.swarms.entry(tor).or_default();
        if s.peer_limit == 0 && limit.is_none() {
            s.peer_limit = DEFAULT_TORRENT_PEER_LIMIT;
        }
        s.peer_limit = limit.unwrap_or(s.peer_limit);
        self.sync_need_peers(tor);
    }

    pub fn remove_torrent(&mut self, tor: TorrentId) -> Vec<PeerConnectionId> {
        self.need_peers.remove(&tor);
        let Some(swarm) = self.swarms.remove(&tor) else {
            return Vec::new();
        };
        let ids: Vec<_> = swarm.connected.into_keys().collect();
        for id in &ids {
            self.by_conn.remove(id);
        }
        ids
    }

    pub fn set_torrent_state(&mut self, tor: TorrentId, is_running: bool, is_done: bool) {
        if let Some(s) = self.swarms.get_mut(&tor) {
            let started = is_running && !s.is_running;
            (s.is_running, s.is_done) = (is_running, is_done);
            if !is_done {
                s.seed_cooldowns.clear();
            }
            if started {
                self.reset_candidates(tor);
            }
            self.sync_need_peers(tor);
        }
    }

    pub fn reset_candidates(&mut self, tor: TorrentId) {
        if let Some(s) = self.swarms.get_mut(&tor) {
            s.candidates.values_mut().for_each(|c| {
                (c.last_attempt_sec, c.fail_count, c.timed_out) = (0, 0, false);
                c.last_redial = None;
            });
        }
    }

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
        let local = match peer.family() {
            IpFamily::V4 => self.local_v4,
            IpFamily::V6 => self.local_v6,
        };
        let priority = local.map_or(0, |l| bep40_priority(l, addr));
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
            let key = |c: &Candidate| (!c.banned, Reverse(c.fail_count), c.priority);
            let worst = s.candidates.iter().min_by_key(|(_, c)| key(c));
            let Some((&wa, _)) = worst.filter(|(_, c)| c.banned || priority > c.priority) else {
                return Ok(false);
            };
            s.candidates.remove(&wa);
        }
        let (last_attempt_sec, banned, fail_count, timed_out) = (0, false, 0, false);
        let c = Candidate {
            addr: peer,
            source,
            priority,
            last_attempt_sec,
            banned,
            fail_count,
            utp_capable: None,
            timed_out,
            last_redial: None,
        };
        s.candidates.insert(addr, c);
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
        let peer = self.validate(addr, bl).inspect_err(|e| {
            if matches!(e, EngineError::PrivacyBlocked(m) if m == counts::BLOCKED_MSG) {
                self.tele
                    .record_pre_admission_reject(PreAdmissionRejectReason::BannedOrBlocked);
            }
        })?;
        let full_g = self.by_conn.len() >= self.global_limit;
        let id = PeerConnectionId(self.next_id);
        let Some(s) = self.swarms.get_mut(&tor) else {
            self.tele
                .record_pre_admission_reject(PreAdmissionRejectReason::UnavailableTorrent);
            return Err(io_err(ErrorKind::NotFound, "unknown torrent"));
        };
        if full_g || s.connected.len() >= s.peer_limit {
            self.tele
                .record_pre_admission_reject(PreAdmissionRejectReason::LimitRefusal);
            self.tele.note_limit_refusal();
            return Err(io_err(ErrorKind::Other, "peer limit reached"));
        }
        if s.candidates.get(&addr).is_some_and(|c| c.banned) || s.strikes.is_banned(addr.ip()) {
            self.tele
                .record_pre_admission_reject(PreAdmissionRejectReason::BannedOrBlocked);
            return Err(EngineError::PrivacyBlocked("peer banned".into()));
        }
        if has_ip(s, addr.ip()) {
            self.tele
                .record_pre_admission_reject(PreAdmissionRejectReason::DuplicateIp);
            return Err(io_err(ErrorKind::AlreadyExists, "duplicate IP"));
        }
        let conn = PeerConnection {
            id,
            torrent: tor,
            addr: peer,
            transport,
            direction,
        };
        let out_src = || {
            s.candidates
                .get(&addr)
                .map_or(PeerSource::Incoming, |c| c.source)
        };
        let src = match direction {
            PeerDirection::Inbound => PeerSource::Incoming,
            PeerDirection::Outbound => out_src(),
        };
        s.ever_from.record(src);
        s.connected.insert(id, conn);
        (self.next_id, _) = (id.0.saturating_add(1), self.by_conn.insert(id, tor));
        let len = self.by_conn.len();
        self.tele.record_accept(transport, direction, src, len);
        self.sync_need_peers(tor);
        Ok(conn)
    }

    pub fn disconnect(&mut self, conn_id: PeerConnectionId) -> Option<PeerConnection> {
        let tor = self.by_conn.remove(&conn_id)?;
        let removed = self.swarms.get_mut(&tor)?.connected.remove(&conn_id)?;
        self.sync_need_peers(tor);
        Some(removed)
    }

    fn sync_need_peers(&mut self, tor: TorrentId) {
        let ok = self
            .swarms
            .get(&tor)
            .is_some_and(|s| s.is_running && s.connected.len() < s.peer_limit);
        let _ = if ok {
            self.need_peers.insert(tor)
        } else {
            self.need_peers.remove(&tor)
        };
    }

    fn swarm_mut(&mut self, tor: TorrentId) -> Result<&mut SwarmState, EngineError> {
        self.swarms
            .get_mut(&tor)
            .ok_or_else(|| io_err(ErrorKind::NotFound, "unknown torrent"))
    }
}

fn io_err(kind: ErrorKind, msg: &str) -> EngineError {
    io::Error::new(kind, msg).into()
}
