//! Apply a finished proxy dial and any planned retries.

use super::*;

impl SessionActor {
    pub(in crate::session::actor) fn finish_dial(&mut self, done: DialDone) {
        self.drain_handshake_feedback();
        if let Some(ok) = done.proxy_ok {
            self.network.discovery.announcer.net_counters().proxy(ok);
        }
        if done.generation != self.network.local.generation {
            return self.pump_http();
        }
        self.network.dial.in_flight_proxy.remove(&done.target);
        if !self.work.closing {
            if let Some(retry) = done.retry {
                self.network.handshakes.push_retry(retry);
            } else if let Err(ref err) = done.result {
                let timed_out =
                    matches!(err, EngineError::Io(e) if e.kind() == io::ErrorKind::TimedOut);
                self.record_dial_err(done.target.0, done.target.1, timed_out);
            }
            let _ = self.on_handshake(Ok(done.result));
            self.pump_http();
        }
    }

    pub(in crate::session::actor) fn encryption_mode(&self) -> EncryptionMode {
        let raw = &self.inbox.config.raw_settings;
        match raw.get("encryption").and_then(Value::as_str) {
            Some("required") => EncryptionMode::EncryptionRequired,
            Some("allowed") => EncryptionMode::ClearPreferred,
            _ => EncryptionMode::EncryptionPreferred,
        }
    }

    pub(in crate::session::actor) fn now_utp(&self) -> u64 {
        self.network.timers.utp_millis(Instant::now())
    }

    pub(in crate::session::actor) fn on_utp_command(
        &mut self,
        first: UtpCommand,
    ) -> Result<(), EngineError> {
        let now = self.now_utp();
        let mut next = Some(first);
        for i in 0..32 {
            let Some(cmd) = next else { break };
            if let Err(UtpCmdErr::Fail(id)) = apply_utp_command(&mut self.network.utp, cmd, now) {
                match self.find_utp_peer(id) {
                    Some(peer) => self.disconnect_with(peer, DisconnectReason::IoError),
                    None => close_conn(&mut self.network.utp, id, now),
                }
            }
            next = (i + 1 < 32 && !self.work.closing)
                .then(|| self.network.utp_commands.try_recv().ok())
                .flatten();
        }
        let events = self.network.utp.drain_events();
        self.on_utp_events(events)
    }

    pub(in crate::session::actor) fn find_utp_peer(
        &self,
        id: UtpConnectionId,
    ) -> Option<PeerConnectionId> {
        self.network
            .utp_ids
            .iter()
            .find_map(|(&p, &s)| (id == s).then_some(p))
    }

    #[cfg(test)]
    pub(in crate::session::actor) fn disconnect(&mut self, peer: PeerConnectionId) {
        self.disconnect_with(peer, DisconnectReason::StopOrShutdown);
    }

    pub(in crate::session::actor) fn has_pending_outbound_utp(&mut self) -> bool {
        let mono = (self.now_utp() / 1000) as i64;
        !self.network.handshakes.is_full_for(false)
            && self.network.dial.waiting.values().any(|&(h, p, conn)| {
                let a = p.socket_addr();
                conn && !self.inbox.state.blocklist.is_blocked(a.ip())
                    && !self.network.strikes.is_banned(a.ip(), mono)
                    && self.network.handshakes.can_start_outbound((h, a))
            })
    }

    pub(in crate::session::actor) fn drain_handshake_retries(&mut self) {
        self.drain_handshake_feedback();
        let now = self.now_utp();
        for id in self.network.handshakes.take_closed_utp() {
            self.network.dial.waiting.remove(&id);
            self.network.handshakes.clear_utp_dial(&id);
            close_conn(&mut self.network.utp, id, now);
        }
        let (_, tcp_ok, _) = transport_prefs(&self.inbox.config.raw_settings);
        let (mode, mono_secs) = (self.encryption_mode(), (now / 1000) as i64);
        for retry in self.network.handshakes.take_retries() {
            let from = retry.utp.map_or(TransportKind::Tcp, |_| TransportKind::Utp);
            if let Some(id) = retry.utp {
                self.network.dial.waiting.remove(&id);
                self.network.handshakes.clear_utp_dial(&id);
                close_conn(&mut self.network.utp, id, now);
            }
            let (addr, tor) = (retry.peer.socket_addr(), &self.inbox.state.torrents);
            let ok_tor = tor
                .id_by_hash(&retry.hash)
                .and_then(|id| tor.torrents.get(&id))
                .is_some_and(accepts_wire);
            let plain = matches!(retry.plan, RetryPlan::RetryPlain { .. });
            let blocked = self.is_ip_blocked(addr.ip());
            let can = !self.work.closing
                && tcp_ok
                && ok_tor
                && !blocked
                && !(plain && mode == EncryptionMode::EncryptionRequired)
                && !self.network.strikes.is_banned(addr.ip(), mono_secs);
            let started = can
                && self
                    .dial_tcp_with_plain(retry.peer, retry.hash, Some(plain))
                    .unwrap_or(false);
            if started {
                self.tel_aux.mse_counts.record_retry(from, Some(retry.plan));
            } else if !self.work.closing {
                self.record_dial_err(retry.hash, addr, false);
            }
        }
    }
}
