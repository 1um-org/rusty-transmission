use super::*;

/// Handshake state owned by the session peer manager.
pub struct HandshakeAux {
    pub dh_pool: DhPool,
    pub utp_prefs: BTreeMap<SocketAddr, UtpPreference>,
    pub feedback_tx: mpsc::Sender<HandshakeFeedback>,
    pub feedback_rx: mpsc::Receiver<HandshakeFeedback>,
}
impl Default for HandshakeAux {
    fn default() -> Self {
        let (feedback_tx, feedback_rx) = mpsc::channel(256);
        Self {
            dh_pool: DhPool::default(),
            utp_prefs: BTreeMap::new(),
            feedback_tx,
            feedback_rx,
        }
    }
}
impl fmt::Debug for HandshakeAux {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HandshakeAux")
    }
}

#[derive(Default)]
pub struct UtpPreference {
    pub failures: u8,
    pub tcp_succeeded: bool,
    pub last_failure: i64,
    pub prefer_tcp_until: i64,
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
