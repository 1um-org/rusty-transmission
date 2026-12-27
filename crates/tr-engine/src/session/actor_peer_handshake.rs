//! Apply a finished handshake to its torrent.

use super::*;

impl SessionActor {
    pub(in crate::session::actor) fn on_handshake(
        &mut self,
        ready: Result<Result<HandshakeReady, EngineError>, JoinError>,
    ) -> Result<(), EngineError> {
        self.drain_failed_dials();
        self.drain_handshake_retries();
        let ready = match ready {
            Ok(Ok(ready)) => {
                if ready.outcome.direction == PeerDirection::Outbound
                    && ready.outcome.transport == TransportKind::Tcp
                {
                    self.network
                        .manager
                        .telemetry_mut()
                        .record_dial(TransportKind::Tcp, DialOutcome::Ok);
                }
                self.tel_aux.mse_counts.record_crypto(&ready.outcome.crypto);
                ready
            }
            Ok(Err(error)) => {
                if let Some(outcome) = tcp_dial_outcome(&error) {
                    self.network
                        .manager
                        .telemetry_mut()
                        .record_dial(TransportKind::Tcp, outcome);
                }
                if !is_pre_handshake(&error) {
                    let was_plain = is_plain_handshake_error(&error);
                    self.tel_aux
                        .mse_counts
                        .record_handshake_failure(was_plain, MseCounts::classify_error(&error));
                }
                log::debug!("Peer handshake failed: {error}");
                return Ok(());
            }
            Err(error) => {
                self.tel_aux
                    .mse_counts
                    .record_handshake_failure(false, HandshakeFailReason::IoOther);
                log::debug!("Peer handshake task failed: {error}");
                return Ok(());
            }
        };
        let mono_secs = (self.now_utp() / 1000) as i64;
        if self
            .network
            .strikes
            .is_banned(ready.outcome.peer.socket_addr().ip(), mono_secs)
        {
            self.network
                .manager
                .telemetry_mut()
                .record_disconnect(DisconnectReason::Banned);
            if let Some(id) = ready.utp {
                self.network.dial.waiting.remove(&id);
                self.network.handshakes.clear_utp_dial(&id);
                let now = self.now_utp();
                close_conn(&mut self.network.utp, id, now);
            }
            return Ok(());
        }
        let torrent = ready.outcome.torrent.torrent;
        let outbound = ready.outcome.direction == PeerDirection::Outbound;
        let peer_ip = ready.outcome.peer.socket_addr().ip();
        if !outbound
            && self
                .inbox
                .state
                .torrents
                .torrents
                .get(&torrent)
                .is_some_and(accepts_wire)
            && !self.network.manager.has_connected_ip(torrent, peer_ip)
        {
            self.evict_for_torrent_inbound(torrent);
        }
        let state = &mut self.inbox.state;
        let tasks = (&mut self.network.tasks, self.network.peer_tx.clone());
        let attached = state
            .torrents
            .torrents
            .get(&torrent)
            .filter(|e| accepts_wire(e))
            .map(|entry| {
                let mut control = PeerControl {
                    manager: &mut self.network.manager,
                    bandwidth: &mut state.bandwidth,
                    pool: &mut state.blocks,
                };
                self.network.book.attach(
                    &mut control,
                    entry,
                    ready.outcome,
                    ready.transport,
                    &state.blocklist,
                    tasks,
                )
            });
        match attached {
            Some(Ok(peer)) => {
                self.network.book.stamp_connected(peer, self.now_utp());
                self.network.peers_by_id.insert(peer, torrent);
                if let Some(id) = ready.utp {
                    self.network.dial.waiting.remove(&id);
                    self.network.handshakes.clear_utp_dial(&id);
                    self.network.utp_ids.insert(peer, id);
                }
                self.prime_peer(peer, torrent);
                self.touch_view();
                if outbound && !self.work.closing {
                    self.dial_peers();
                }
            }
            other => {
                if other.is_none() {
                    self.network
                        .manager
                        .note_pre_admission_reject(PreAdmissionRejectReason::UnavailableTorrent);
                }
                if let Some(id) = ready.utp {
                    self.network.dial.waiting.remove(&id);
                    self.network.handshakes.clear_utp_dial(&id);
                    let now = self.now_utp();
                    close_conn(&mut self.network.utp, id, now);
                }
            }
        }
        Ok(())
    }
}
