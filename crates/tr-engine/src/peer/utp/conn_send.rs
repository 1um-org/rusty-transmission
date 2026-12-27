use bytes::Bytes;

use crate::net::udp_mux::UdpTx;
use crate::peer::utp::UtpTelemetry;
use crate::peer::utp::conn::{Connection, Outcome, Phase};
use crate::peer::utp::pkt::{HEADER_LEN, Header, Packet, PacketKind, timestamp, udp_mtu};
use crate::peer::utp::send_queue::SentPacket;

const KEEPALIVE_MS: u64 = 29_000;
const ZERO_WINDOW_MS: u64 = 15_000;
const MAX_SEND_PER_TICK: usize = 32;
const MAX_RTO_RESENDS_PER_TICK: usize = 2;

impl Connection {
    pub(in crate::peer::utp) fn issue_ack(
        &mut self,
        udp: &UdpTx,
        tel: &mut UtpTelemetry,
        now: u64,
        room: usize,
    ) {
        let reopened = self.last_window == Some(0) && self.rx.window().min(room) > 0;
        if self.ack_pending || (reopened && !matches!(self.phase, Phase::SynSent(_))) {
            let next = self.tx.next;
            if self.send(udp, PacketKind::State, next, &[], now, room) == Some(true) {
                tel.sack = tel.sack.saturating_add(1);
            }
        }
    }

    /// Fast-resends first, so loss shrinks cwnd, then sends queued data. RTO is left to `tick`.
    pub(in crate::peer::utp) fn pump(
        &mut self,
        udp: &UdpTx,
        tel: &mut UtpTelemetry,
        now: u64,
        room: usize,
    ) {
        // No packet reaches this age, so only fast resends run and none can time out.
        self.retransmit(udp, tel, now, room, u64::MAX);
        self.burst(udp, tel, now, room);
    }

    /// Sends up to `MAX_SEND_PER_TICK` data packets, counting a hit when the cap ends the burst.
    fn burst(&mut self, udp: &UdpTx, tel: &mut UtpTelemetry, now: u64, room: usize) {
        let mut sent = 0;
        while sent < MAX_SEND_PER_TICK && self.send_data(udp, tel, now, room) {
            sent += 1;
        }
        let hit = u64::from(sent == MAX_SEND_PER_TICK);
        tel.burst_cap_hits = tel.burst_cap_hits.saturating_add(hit);
    }

    pub(in crate::peer::utp) fn tick(
        &mut self,
        udp: &UdpTx,
        tel: &mut UtpTelemetry,
        now: u64,
        room: usize,
    ) -> Outcome {
        if self.feed.is_closed() {
            self.close(now);
        }
        match self.phase {
            Phase::SynSent(deadline)
            | Phase::SynReceived(deadline)
            | Phase::Closing(Some(deadline))
                if now >= deadline =>
            {
                return Outcome::TimedOut;
            }
            Phase::Linger(deadline) if now >= deadline => return Outcome::Closed,
            Phase::SynSent(_) if self.tx.sent.is_empty() => {
                self.send_new(udp, PacketKind::Syn, Bytes::new(), false, now, room);
                return Outcome::Active;
            }
            _ => {}
        }
        self.mtu.tick(now);
        let rto = self.congestion.rto();
        if self.retransmit(udp, tel, now, room, rto) == Outcome::TimedOut {
            return Outcome::TimedOut;
        }
        self.burst(udp, tel, now, room);
        if self.phase == Phase::Closing(None)
            && self.tx.bytes() == 0
            && self.send_new(udp, PacketKind::Fin, Bytes::new(), false, now, room)
        {
            self.phase = Phase::FinSent;
        }
        if self.phase == Phase::Established && now.saturating_sub(self.last_sent) >= KEEPALIVE_MS {
            self.ack_pending = true;
        }
        self.issue_ack(udp, tel, now, room);
        Outcome::Active
    }

    fn send_data(&mut self, udp: &UdpTx, tel: &mut UtpTelemetry, now: u64, room: usize) -> bool {
        if !matches!(
            self.phase,
            Phase::SynReceived(_) | Phase::Established | Phase::Closing(_)
        ) {
            return false;
        }
        let probe_pending = self.tx.sent.iter().any(|packet| packet.mtu_probe);
        let mtu = if probe_pending {
            self.mtu.floor()
        } else {
            self.mtu.candidate()
        };
        let window = if self
            .zero_since
            .is_some_and(|since| now.saturating_sub(since) >= ZERO_WINDOW_MS)
        {
            self.mtu.floor()
        } else {
            self.remote_window
        };
        let cap = self
            .congestion
            .window()
            .min(window)
            .saturating_sub(self.tx.in_flight());
        if self.tx.bytes() > self.tx.in_flight() && cap < mtu - HEADER_LEN {
            self.congestion.full(now);
        }
        let Some(payload) = self.tx.next_payload(cap.min(mtu - HEADER_LEN)) else {
            return false;
        };
        let probe = payload.len() + HEADER_LEN > self.mtu.floor();
        let sent = self.send_new(udp, PacketKind::Data, payload, probe, now, room);
        if sent && probe {
            tel.mtu_probes = tel.mtu_probes.saturating_add(1);
        }
        sent
    }

    fn send_new(
        &mut self,
        udp: &UdpTx,
        kind: PacketKind,
        payload: Bytes,
        mtu_probe: bool,
        now: u64,
        room: usize,
    ) -> bool {
        let seq = self.tx.next;
        if self.send(udp, kind, seq, &payload, now, room).is_none() {
            return false;
        }
        self.tx.remember(SentPacket {
            kind,
            seq,
            payload,
            at: now,
            tries: 0,
            mtu_probe,
            fast_resend: false,
        });
        true
    }

    fn retransmit(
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

    fn send(
        &mut self,
        udp: &UdpTx,
        kind: PacketKind,
        seq: u16,
        payload: &[u8],
        now: u64,
        room: usize,
    ) -> Option<bool> {
        let sack = self.rx.sack();
        let with_sack = kind == PacketKind::State && sack != [0; 4];
        let sack = if with_sack { sack.as_slice() } else { &[] };
        let window = self
            .rx
            .window()
            .min(room)
            .min(self.rx_cap().saturating_sub(self.rx.bytes()));
        let header = Header {
            kind,
            connection_id: if kind == PacketKind::Syn {
                self.recv_cid
            } else {
                self.send_cid
            },
            timestamp: timestamp(now),
            timestamp_delta: self.reply_delay,
            window: window as u32,
            seq,
            ack: if kind == PacketKind::Syn {
                0
            } else {
                self.rx.ack()
            },
        };
        let packet = Packet {
            header,
            sack,
            payload,
        };
        if !packet
            .encode(udp_mtu(self.remote))
            .is_ok_and(|bytes| udp.try_send_vec(self.remote, bytes))
        {
            return None;
        }
        self.last_sent = now;
        self.last_window = Some(window);
        self.ack_pending = false;
        Some(with_sack)
    }
}
