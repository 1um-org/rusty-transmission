use super::*;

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
    pub(in crate::peer::mgr) prev_attempt_sec: i64,
    pub banned: bool,
    pub fail_count: u8,
    pub utp_capable: Option<bool>,
    pub(in crate::peer::mgr) timed_out: bool,
    pub(in crate::peer::mgr) last_redial: Option<(i64, RedialReason)>,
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
    pub(in crate::peer::mgr) dial_cursor: Option<SocketAddr>,
    pub(in crate::peer::mgr) seed_cooldowns: BTreeMap<SocketAddr, SeedCooldown>,
    pub(in crate::peer::mgr) short_session_backoff: BTreeMap<SocketAddr, (u8, Option<i64>)>,
}
