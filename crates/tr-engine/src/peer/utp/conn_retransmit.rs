use super::*;

impl Connection {
    pub(super) fn retransmit(
        &mut self,
        udp: &UdpTx,
        tel: &mut UtpTelemetry,
        now: u64,
        room: usize,
        rto: u64,
    ) -> Outcome {
        let mut sent_total = 0usize;
        while sent_total < MAX_SEND_PER_TICK {
            let Some(index) = self.tx.sent.iter().position(|packet| packet.fast_resend) else {
                break;
            };
            let Some(packet) = self.tx.sent.get(index) else {
                break;
            };
            let max_tries = if packet.kind == PacketKind::Syn { 2 } else { 4 };
            if packet.tries >= max_tries {
                return Outcome::TimedOut;
            }
            let (kind, seq, payload, probe) = (
                packet.kind,
                packet.seq,
                packet.payload.clone(),
                packet.mtu_probe,
            );
            if self.send(udp, kind, seq, &payload, now, room).is_none() {
                return Outcome::Active;
            }
            sent_total += 1;
            if let Some(packet) = self.tx.sent.get_mut(index) {
                packet.at = now;
                packet.tries += 1;
                packet.fast_resend = false;
                packet.mtu_probe = false;
            }
            if probe {
                tel.mtu_probe_failures = tel.mtu_probe_failures.saturating_add(1);
                self.mtu.failed(payload.len() + HEADER_LEN);
            } else {
                tel.fast_resend = tel.fast_resend.saturating_add(1);
                self.congestion.loss(now);
            }
        }

        let mut expired: Vec<(u64, usize)> = self
            .tx
            .sent
            .iter()
            .enumerate()
            .filter(|(_, packet)| now.saturating_sub(packet.at) >= rto)
            .map(|(index, packet)| (packet.at, index))
            .collect();
        if expired.is_empty() {
            return Outcome::Active;
        }
        let mut has_non_probe = false;
        for &(_, index) in &expired {
            let Some(packet) = self.tx.sent.get(index) else {
                continue;
            };
            let max_tries = if packet.kind == PacketKind::Syn { 2 } else { 4 };
            if packet.tries >= max_tries {
                return Outcome::TimedOut;
            }
            if !packet.mtu_probe {
                has_non_probe = true;
            }
        }
        if has_non_probe
            && self
                .last_timeout_at
                .is_none_or(|at| now.saturating_sub(at) >= rto)
        {
            tel.rto_events = tel.rto_events.saturating_add(1);
            self.last_timeout_at = Some(now);
            self.congestion
                .timeout(self.mtu.candidate() - HEADER_LEN, now);
        }

        expired.sort_unstable();
        let rto_cap = MAX_RTO_RESENDS_PER_TICK.min(MAX_SEND_PER_TICK.saturating_sub(sent_total));
        for (_, index) in expired.into_iter().take(rto_cap) {
            let Some(packet) = self.tx.sent.get(index) else {
                continue;
            };
            let (kind, seq, payload, probe) = (
                packet.kind,
                packet.seq,
                packet.payload.clone(),
                packet.mtu_probe,
            );
            if self.send(udp, kind, seq, &payload, now, room).is_none() {
                break;
            }
            if let Some(packet) = self.tx.sent.get_mut(index) {
                packet.at = now;
                packet.tries += 1;
                packet.mtu_probe = false;
            }
            if probe {
                tel.mtu_probe_failures = tel.mtu_probe_failures.saturating_add(1);
                self.mtu.failed(payload.len() + HEADER_LEN);
            } else {
                tel.rto = tel.rto.saturating_add(1);
            }
        }
        Outcome::Active
    }
}
