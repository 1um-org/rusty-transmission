//! uTP receive and acknowledgement handling.

use bytes::Bytes;

use super::{Connection, Outcome, Phase};
use crate::peer::utp::UtpTelemetry;
use crate::peer::utp::pkt::{HEADER_LEN, Packet, PacketKind, timestamp};
use crate::peer::utp::reorder::{Insert, ReceiveQueue};

impl Connection {
    pub fn on_packet(
        &mut self,
        packet: Packet<'_>,
        tel: &mut UtpTelemetry,
        now: u64,
        room: usize,
    ) -> Outcome {
        self.on_packet_inner(packet, tel, now, room, None)
    }

    pub fn on_packet_bytes(
        &mut self,
        bytes: Bytes,
        tel: &mut UtpTelemetry,
        now: u64,
        room: usize,
    ) -> Outcome {
        let Ok(packet) = Packet::decode(&bytes) else {
            tel.malformed_closes = tel.malformed_closes.saturating_add(1);
            return Outcome::Closed;
        };
        let payload = if packet.payload.len() >= 64
            && bytes.len().saturating_sub(packet.payload.len()) <= 128
        {
            bytes.slice_ref(packet.payload)
        } else {
            Bytes::copy_from_slice(packet.payload)
        };
        self.on_packet_inner(packet, tel, now, room, Some(payload))
    }

    fn on_packet_inner(
        &mut self,
        packet: Packet<'_>,
        tel: &mut UtpTelemetry,
        now: u64,
        room: usize,
        payload: Option<Bytes>,
    ) -> Outcome {
        let header = packet.header;
        self.reply_delay = timestamp(now).wrapping_sub(header.timestamp);
        match header.kind {
            PacketKind::Reset => {
                return Outcome::Reset;
            }
            PacketKind::Syn => {
                if matches!(self.phase, Phase::SynReceived(_) | Phase::Established) {
                    self.ack_pending = true;
                }
                return Outcome::Active;
            }
            _ => {}
        }
        if matches!(self.phase, Phase::Linger(_)) && !self.established {
            return Outcome::Active;
        }
        if matches!(self.phase, Phase::SynSent(_)) {
            if header.kind != PacketKind::State
                || self.tx.sent.front().is_none_or(|syn| syn.seq != header.ack)
            {
                return Outcome::Active;
            }
            self.rx = ReceiveQueue::new(header.seq);
            self.phase = Phase::Established;
            self.established = true;
            self.on_ack(packet, now);
            return Outcome::Connected;
        }
        let mut connected = false;
        let before = self.tx.bytes();
        let acked = self.on_ack(packet, now);
        match self.phase {
            Phase::SynReceived(_)
                if acked
                    || (matches!(header.kind, PacketKind::Data | PacketKind::State)
                        && header.ack == self.tx.next.wrapping_sub(1)) =>
            {
                self.phase = Phase::Established;
                self.established = true;
                connected = true;
            }
            Phase::Closing(Some(_)) if acked => self.phase = Phase::Closing(None),
            Phase::SynReceived(_) | Phase::Closing(Some(_)) => return Outcome::Active,
            _ => {}
        }
        let room = room
            .saturating_add(before - self.tx.bytes())
            .min(self.rx_cap().saturating_sub(self.rx.bytes()));
        let closing = matches!(
            self.phase,
            Phase::Closing(_) | Phase::FinSent | Phase::Linger(_)
        ) || self.feed.is_closed();
        if header.kind == PacketKind::Data && packet.payload.is_empty() {
            return if connected {
                Outcome::Connected
            } else {
                Outcome::Active
            };
        }
        if header.kind == PacketKind::Data && closing {
            if self.rx.discard_closing_data(header.seq) {
                self.ack_pending = true;
                if self.rx.ended() && self.phase == Phase::Established {
                    self.phase = Phase::Closing(None);
                }
            }
            return if connected {
                Outcome::Connected
            } else {
                Outcome::Active
            };
        }
        if matches!(header.kind, PacketKind::Data | PacketKind::Fin) {
            let wanted = !closing && !packet.payload.is_empty();
            let fin = header.kind == PacketKind::Fin;
            let inserted = if let Some(payload) = payload {
                let payload = if closing { Bytes::new() } else { payload };
                self.rx.insert_bytes(header.seq, payload, fin, room)
            } else {
                let slice: &[u8] = if closing { &[] } else { packet.payload };
                self.rx.insert(header.seq, slice, fin, room)
            };
            let dropped = wanted && inserted == Insert::Dropped;
            tel.rx_drops = tel.rx_drops.saturating_add(u64::from(dropped));
            self.ack_pending = true;
            if self.rx.ended() && self.phase == Phase::Established {
                self.phase = Phase::Closing(None);
            }
        }
        if connected {
            Outcome::Connected
        } else {
            Outcome::Active
        }
    }

    fn on_ack(&mut self, packet: Packet<'_>, now: u64) -> bool {
        let Some(ack) = self.tx.acknowledge(packet, now) else {
            return false;
        };
        self.remote_window = packet.header.window as usize;
        if self.remote_window == 0 {
            self.zero_since.get_or_insert(now);
        } else {
            self.zero_since = None;
        }
        if let Some(probe) = ack.probe {
            self.mtu.acknowledged(probe + HEADER_LEN);
        }
        self.congestion.acknowledge(
            ack.bytes,
            packet.header.timestamp_delta,
            ack.rtt,
            self.mtu.candidate() - HEADER_LEN,
            now,
        );
        if ack.fin && self.phase == Phase::FinSent {
            self.phase = Phase::Linger(now.saturating_add(self.congestion.rto().saturating_mul(2)));
        }
        true
    }

    pub fn deliver(&mut self) -> bool {
        self.rx
            .deliver(|bytes| self.feed.try_send(bytes.clone()).is_ok())
    }

    pub fn read_drained(&mut self) {
        let queued_chunks = self
            .feed
            .max_capacity()
            .saturating_sub(self.feed.capacity());
        if self.rx.read_drained(queued_chunks) {
            self.ack_pending = true;
        }
    }
}
