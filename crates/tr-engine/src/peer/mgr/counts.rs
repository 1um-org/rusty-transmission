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
    /// rate. The hold is short, so a peer that became useful waits at most that long, and the
    /// drop history still ages out. Returns whether a retry already followed the same drop.
    pub fn retry(&mut self, now: i64) -> bool {
        let repeat = self.retries > 0;
        self.retries = self.retries.saturating_add(1);
        self.undo = Some((now, self.until));
        self.until = now.saturating_add(SEED_COOLDOWN_MIN_SEC);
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
mod seed_cooldown_tests {
    use std::net::SocketAddr;

    use super::SeedCooldown;
    use crate::discovery::blocklist::Blocklist;
    use crate::error::EngineError;
    use crate::net::FamilyPolicy;
    use crate::peer::mgr::PeerManager;
    use crate::peer::mgr::dial::{
        SEED_COOLDOWN_MAX_SEC, SEED_COOLDOWN_MIN_SEC, SEED_COOLDOWN_REPEAT_SEC,
    };
    use crate::peer::{PeerDirection, PeerSource, TransportKind};
    use crate::stats::telemetry::Telemetry;
    use crate::torrent::TorrentId;

    const TOR: TorrentId = TorrentId(1);

    fn setup() -> Result<(PeerManager, Blocklist, SocketAddr), EngineError> {
        let (mut m, bl) = (
            PeerManager::new(50, FamilyPolicy::V4Only),
            Blocklist::new(false),
        );
        let addr = SocketAddr::from(([10, 1, 0, 1], 6881));
        m.register_torrent(TOR, None);
        m.set_torrent_state(TOR, true, true);
        m.add_candidate(TOR, addr, PeerSource::Tracker, &bl)?;
        Ok((m, bl, addr))
    }

    fn retries(m: &mut PeerManager) -> (u64, u64) {
        let mut t = Telemetry::default();
        m.drain_telemetry(&mut t);
        let x = &t.transport;
        (
            x.retries_after_redundant_seed,
            x.repeat_retries_after_redundant_seed,
        )
    }

    #[test]
    fn remote_that_accepts_then_closes_gets_one_dial_per_hold() -> Result<(), EngineError> {
        let (mut m, bl, addr) = setup()?;
        m.note_redundant_seed(TOR, addr, PeerDirection::Outbound, 0);
        let (start, mut dials) = (SEED_COOLDOWN_MAX_SEC, Vec::new());
        for now in start..start + 3600 {
            if m.next_dial_candidates(now, 8, 5, &bl).is_empty() {
                continue;
            }
            dials.push(now);
            // The accept clears `fail_count`; the remote then closes, so nothing re-notes it.
            let out = PeerDirection::Outbound;
            let c = m.accept_connection(TOR, addr, TransportKind::Tcp, out, &bl)?;
            assert!(m.disconnect(c.id).is_some());
        }
        assert_eq!(dials.len(), 12, "{dials:?}");
        let hold = |w: &[i64]| matches!(w, [a, b] if b - a == SEED_COOLDOWN_MIN_SEC);
        assert!(dials.windows(2).all(hold));
        assert_eq!(retries(&mut m), (12, 11));
        Ok(())
    }

    #[test]
    fn undone_retry_is_due_again_and_uncounted() -> Result<(), EngineError> {
        let (mut m, bl, addr) = setup()?;
        m.note_redundant_seed(TOR, addr, PeerDirection::Outbound, 0);
        let first = SEED_COOLDOWN_MAX_SEC;
        for now in [first, first + SEED_COOLDOWN_MIN_SEC] {
            assert_eq!(m.next_dial_candidates(now, 8, 5, &bl).len(), 1);
            m.undo_dial_attempt(TOR, addr, now - 1);
            assert!(m.next_dial_candidates(now, 8, 5, &bl).is_empty());
            m.undo_dial_attempt(TOR, addr, now);
            m.undo_dial_attempt(TOR, addr, now);
            assert_eq!(m.next_dial_candidates(now, 8, 5, &bl).len(), 1);
        }
        assert_eq!(retries(&mut m), (2, 1));
        Ok(())
    }

    #[test]
    fn retries_and_undo_never_extend_the_drop_history() {
        let mut cd = SeedCooldown::new(1_000, 2);
        let edge = 1_000 + SEED_COOLDOWN_REPEAT_SEC;
        assert!(!cd.retry(edge - 1));
        assert_eq!(cd.until, edge - 1 + SEED_COOLDOWN_MIN_SEC);
        assert!(!cd.stale(edge + 1));
        assert_eq!((cd.hits_at(edge), cd.hits_at(edge + 1)), (2, 0));
        assert_eq!(cd.undo_retry(edge - 1), Some(false));
        assert_eq!(cd, SeedCooldown::new(1_000, 2));
        assert!(!cd.stale(edge) && cd.stale(edge + 1));
    }

    #[test]
    fn long_idle_candidate_is_dialed_fresh() -> Result<(), EngineError> {
        let (mut m, bl, addr) = setup()?;
        m.note_redundant_seed(TOR, addr, PeerDirection::Outbound, 0);
        let first = SEED_COOLDOWN_MAX_SEC;
        assert_eq!(m.next_dial_candidates(first, 8, 5, &bl).len(), 1);
        let later = first + 12 * 3600;
        assert_eq!(m.next_dial_candidates(later, 8, 5, &bl).len(), 1);
        assert_eq!(retries(&mut m), (1, 0));
        assert!(m.swarm(TOR).is_some_and(|s| s.seed_cooldowns.is_empty()));
        Ok(())
    }

    #[test]
    fn inbound_drop_after_old_history_starts_the_short_hold() -> Result<(), EngineError> {
        let (mut m, bl, addr) = setup()?;
        m.note_redundant_seed(TOR, addr, PeerDirection::Outbound, 0);
        // Retries keep the entry alive until the drop itself is too old to count.
        let mut now = SEED_COOLDOWN_MAX_SEC;
        while now <= SEED_COOLDOWN_MAX_SEC + SEED_COOLDOWN_REPEAT_SEC {
            assert_eq!(m.next_dial_candidates(now, 8, 5, &bl).len(), 1);
            now += SEED_COOLDOWN_MIN_SEC;
        }
        m.note_redundant_seed(TOR, addr, PeerDirection::Inbound, now);
        let due = now + SEED_COOLDOWN_MAX_SEC;
        assert_eq!(m.next_dial_candidates(due, 8, 5, &bl).len(), 1);
        Ok(())
    }
}
