//! One connection's handshake, receive window, and close lifecycle.

use std::io;
use std::net::SocketAddr;

use bytes::Bytes;

use crate::net::udp_mux::UdpTx;
use crate::peer::utp::congestion::{Congestion, MtuSearch};
use crate::peer::utp::pkt::{HEADER_LEN, Header, Packet, PacketKind, timestamp, udp_mtu};
use crate::peer::utp::reorder::{ReceiveQueue, SendQueue};
use crate::peer::utp::{UtpStreamCmd, UtpStreamFeed};

#[path = "conn_send.rs"]
mod conn_send;

const PRE_HANDSHAKE_RX_CAP: usize = 64 * 1024;
const POST_HANDSHAKE_RX_CAP: usize = 256 * 1024;
/// Bytes each stream may always buffer, so a global-limit squeeze never kills it.
const STREAM_RESERVE: usize = 64 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    SynSent(u64),
    SynReceived(u64),
    Established,
    Closing(Option<u64>),
    FinSent,
    Linger(u64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Outcome {
    Active,
    Connected,
    Reset,
    TimedOut,
    Closed,
}

pub(super) struct Connection {
    pub remote: SocketAddr,
    pub recv_cid: u16,
    pub send_cid: u16,
    phase: Phase,
    rx: ReceiveQueue,
    tx: SendQueue,
    feed: UtpStreamFeed,
    congestion: Congestion,
    mtu: MtuSearch,
    remote_window: usize,
    zero_since: Option<u64>,
    last_sent: u64,
    reply_delay: u32,
    ack_pending: bool,
    last_window: Option<usize>,
    /// Set once the three-way handshake completed; gates Linger packet handling.
    established: bool,
    /// Start of the last RTO epoch that already penalised congestion.
    last_timeout_at: Option<u64>,
}

impl Connection {
    pub fn new(
        remote: SocketAddr,
        cid: u16,
        seq: u16,
        incoming: Option<Header>,
        feed: UtpStreamFeed,
        now: u64,
    ) -> Self {
        let mtu = MtuSearch::new(udp_mtu(remote), now);
        let congestion = Congestion::new(mtu.candidate() - HEADER_LEN, now);
        let (recv_cid, send_cid, phase, rx, remote_window, reply_delay) =
            if let Some(syn) = incoming {
                (
                    cid.wrapping_add(1),
                    cid,
                    Phase::SynReceived(now.saturating_add(congestion.rto())),
                    ReceiveQueue::new(syn.seq.wrapping_add(1)),
                    syn.window as usize,
                    timestamp(now).wrapping_sub(syn.timestamp),
                )
            } else {
                (
                    cid,
                    cid.wrapping_add(1),
                    Phase::SynSent(now.saturating_add(30_000)),
                    ReceiveQueue::new(0),
                    0,
                    0,
                )
            };
        Self {
            remote,
            recv_cid,
            send_cid,
            phase,
            rx,
            tx: SendQueue::new(seq),
            feed,
            congestion,
            mtu,
            remote_window,
            zero_since: incoming.filter(|syn| syn.window == 0).map(|_| now),
            last_sent: now,
            reply_delay,
            ack_pending: incoming.is_some(),
            last_window: None,
            established: false,
            last_timeout_at: None,
        }
    }

    /// True while an ACK or window update is still owed to the peer.
    pub fn ack_wanted(&self) -> bool {
        self.ack_pending || self.last_window == Some(0)
    }

    /// Per-connection receive budget: small until the peer completes the handshake.
    fn rx_cap(&self) -> usize {
        if matches!(self.phase, Phase::SynReceived(_)) {
            PRE_HANDSHAKE_RX_CAP
        } else {
            POST_HANDSHAKE_RX_CAP
        }
    }

    pub fn buffered(&self) -> usize {
        self.rx.bytes() + self.tx.bytes()
    }

    pub fn command(
        &mut self,
        command: &UtpStreamCmd,
        udp: &UdpTx,
        now: u64,
        room: usize,
    ) -> io::Result<()> {
        match command {
            UtpStreamCmd::Write(bytes) => {
                self.write(bytes.clone(), room)?;
                self.pump(udp, now, room);
                return Ok(());
            }
            UtpStreamCmd::Close => self.close(now),
            UtpStreamCmd::ReadDrained => self.read_drained(),
        }
        Ok(())
    }

    fn write(&mut self, data: Bytes, room: usize) -> io::Result<()> {
        if !matches!(
            self.phase,
            Phase::SynSent(_) | Phase::SynReceived(_) | Phase::Established
        ) {
            return Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "uTP connection is closing",
            ));
        }
        if data.len() > room && self.tx.bytes() + data.len() > STREAM_RESERVE {
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "uTP in-flight limit reached",
            ));
        }
        self.tx.push(data);
        Ok(())
    }

    fn close(&mut self, now: u64) {
        self.phase = match self.phase {
            Phase::SynReceived(deadline) if self.tx.bytes() != 0 => Phase::Closing(Some(deadline)),
            Phase::SynSent(_) | Phase::SynReceived(_) => Phase::Linger(now),
            Phase::Established => Phase::Closing(None),
            state => state,
        };
    }

    pub fn on_packet(&mut self, packet: Packet<'_>, now: u64, room: usize) -> Outcome {
        self.on_packet_inner(packet, now, room, None)
    }

    pub fn on_packet_bytes(&mut self, bytes: Bytes, now: u64, room: usize) -> Outcome {
        let Ok(packet) = Packet::decode(&bytes) else {
            return Outcome::Closed;
        };
        let payload = if bytes.len().saturating_sub(packet.payload.len()) <= 128 {
            bytes.slice_ref(packet.payload)
        } else {
            Bytes::copy_from_slice(packet.payload)
        };
        self.on_packet_inner(packet, now, room, Some(payload))
    }

    fn on_packet_inner(
        &mut self,
        packet: Packet<'_>,
        now: u64,
        room: usize,
        payload: Option<Bytes>,
    ) -> Outcome {
        let header = packet.header;
        self.reply_delay = timestamp(now).wrapping_sub(header.timestamp);
        match header.kind {
            PacketKind::Reset => return Outcome::Reset,
            PacketKind::Syn => {
                if matches!(self.phase, Phase::SynReceived(_) | Phase::Established) {
                    self.ack_pending = true;
                }
                return Outcome::Active;
            }
            _ => {}
        }
        // A closed-before-handshake lingering entry accepts nothing but Reset/Syn.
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
        if matches!(header.kind, PacketKind::Data | PacketKind::Fin) {
            if let Some(payload) = payload {
                self.rx.insert_bytes(header.seq, payload, header.kind == PacketKind::Fin, room);
            } else {
                self.rx.insert(header.seq, packet.payload, header.kind == PacketKind::Fin, room);
            }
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
