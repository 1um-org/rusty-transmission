//! Sequence-space receive reordering and transmit acknowledgment tracking.

use std::collections::{BTreeMap, VecDeque};

use bytes::Bytes;

use crate::peer::utp::UtpTelemetry;
use crate::peer::utp::pkt::{Packet, PacketKind};

pub const RECEIVE_WINDOW: usize = 256 * 1024;
const MAX_SEQUENCE_WINDOW: usize = 1024;
const MAX_OOO_SMALL_PACKETS: usize = 64;
const MAX_OOO_PACKETS: usize = 264;
const SMALL_OOO_PAYLOAD: usize = 512;
const SACK_BYTES: usize = 4;
const MAX_FAST_RESENDS: usize = 4;

pub(super) struct ReceiveQueue {
    next: u16,
    bytes: usize,
    pending: BTreeMap<u16, Bytes>,
    ready: VecDeque<Bytes>,
    delivered: VecDeque<usize>,
    fin: Option<u16>,
    ended: bool,
}

impl ReceiveQueue {
    pub fn new(next: u16) -> Self {
        Self {
            next,
            bytes: 0,
            pending: BTreeMap::new(),
            ready: VecDeque::new(),
            delivered: VecDeque::new(),
            fin: None,
            ended: false,
        }
    }

    pub const fn ack(&self) -> u16 {
        self.next.wrapping_sub(1)
    }
    pub const fn bytes(&self) -> usize {
        self.bytes
    }
    pub fn window(&self) -> usize {
        let occupied = self.pending.len() + self.ready.len() + self.delivered.len();
        if occupied >= MAX_SEQUENCE_WINDOW {
            0
        } else {
            RECEIVE_WINDOW - self.bytes
        }
    }
    pub const fn ended(&self) -> bool {
        self.ended
    }
    #[cfg(test)]
    pub(super) fn pending_len(&self) -> usize {
        self.pending.len()
    }

    pub fn insert(&mut self, seq: u16, payload: &[u8], fin: bool, global_room: usize) {
        self.insert_bytes(seq, Bytes::copy_from_slice(payload), fin, global_room);
    }

    pub fn insert_bytes(&mut self, seq: u16, payload: Bytes, fin: bool, global_room: usize) {
        if self.ended
            || (!fin && payload.is_empty())
            || (fin && self.fin.is_some())
            || usize::from(seq.wrapping_sub(self.next)) >= MAX_SEQUENCE_WINDOW
            || self.pending.contains_key(&seq)
            || payload.len() > self.window().min(global_room)
        {
            return;
        }
        if seq != self.next {
            let cap = if payload.len() < SMALL_OOO_PAYLOAD {
                MAX_OOO_SMALL_PACKETS
            } else {
                MAX_OOO_PACKETS
            };
            if self.pending.len() >= cap {
                return;
            }
        }
        if fin && self.fin.is_none() {
            self.fin = Some(seq);
        }
        self.bytes += payload.len();
        self.pending.insert(seq, payload);
        while let Some(bytes) = self.pending.remove(&self.next) {
            let seq = self.next;
            self.next = self.next.wrapping_add(1);
            if !bytes.is_empty() {
                self.ready.push_back(bytes);
            }
            if self.fin == Some(seq) {
                self.mark_ended();
                break;
            }
        }
    }

    fn mark_ended(&mut self) {
        self.ended = true;
        self.bytes -= self.pending.values().map(Bytes::len).sum::<usize>();
        self.pending.clear();
    }

    pub fn discard_closing_data(&mut self, seq: u16) -> bool {
        if self.ended {
            return false;
        }
        if seq != self.next {
            return usize::from(self.next.wrapping_sub(seq)) <= MAX_SEQUENCE_WINDOW;
        }
        self.next = self.next.wrapping_add(1);
        while let Some(bytes) = self.pending.remove(&self.next) {
            let s = self.next;
            self.next = self.next.wrapping_add(1);
            self.bytes -= bytes.len();
            if self.fin == Some(s) {
                self.mark_ended();
                break;
            }
        }
        true
    }

    pub fn sack(&self) -> [u8; SACK_BYTES] {
        let mut mask = [0; SACK_BYTES];
        for seq in self.pending.keys() {
            let bit = usize::from(seq.wrapping_sub(self.next.wrapping_add(1)));
            if bit < 30
                && let Some(byte) = mask.get_mut(bit / 8)
            {
                *byte |= 1 << (bit % 8);
            }
        }
        mask
    }

    pub fn deliver(&mut self, mut enqueue: impl FnMut(&Bytes) -> bool) -> bool {
        let mut readable = false;
        while let Some(front) = self.ready.front() {
            if !enqueue(front) {
                break;
            }
            self.delivered.push_back(front.len());
            self.ready.pop_front();
            readable = true;
        }
        readable
    }

    pub fn read_drained(&mut self, queued_chunks: usize) -> bool {
        let mut drained = false;
        while self.delivered.len() > queued_chunks
            && let Some(bytes) = self.delivered.pop_front()
        {
            self.bytes -= bytes;
            drained = true;
        }
        drained
    }
}

pub(super) struct SentPacket {
    pub kind: PacketKind,
    pub seq: u16,
    pub payload: Bytes,
    pub at: u64,
    pub tries: u8,
    pub mtu_probe: bool,
    pub fast_resend: bool,
}

pub(super) struct SendQueue {
    pub next: u16,
    pub sent: VecDeque<SentPacket>,
    queued: VecDeque<Bytes>,
    bytes: usize,
    in_flight: usize,
    last_ack: u16,
    duplicates: u8,
    pub tele: UtpTelemetry,
}

#[derive(Default)]
pub(super) struct Acknowledgment {
    pub bytes: usize,
    pub rtt: Option<u64>,
    pub probe: Option<usize>,
    pub fin: bool,
}

impl SendQueue {
    pub fn new(next: u16) -> Self {
        Self {
            next,
            sent: VecDeque::new(),
            queued: VecDeque::new(),
            bytes: 0,
            in_flight: 0,
            last_ack: next.wrapping_sub(1),
            duplicates: 0,
            tele: UtpTelemetry::default(),
        }
    }

    pub const fn bytes(&self) -> usize {
        self.bytes
    }
    pub const fn in_flight(&self) -> usize {
        self.in_flight
    }

    pub fn push(&mut self, bytes: Bytes) {
        if !bytes.is_empty() {
            self.bytes += bytes.len();
            self.queued.push_back(bytes);
        }
    }

    pub fn next_payload(&self, cap: usize) -> Option<Bytes> {
        if cap == 0 || usize::from(self.next.wrapping_sub(self.last_ack)) >= MAX_SEQUENCE_WINDOW {
            return None;
        }
        let front = self.queued.front()?;
        front
            .get(..cap.min(front.len()))
            .map(|slice| front.slice_ref(slice))
    }

    pub fn remember(&mut self, packet: SentPacket) {
        let bytes = packet.payload.len();
        if let Some(front) = self.queued.front_mut() {
            if front.len() == bytes {
                self.queued.pop_front();
            } else {
                drop(front.split_to(bytes));
            }
        }
        self.in_flight += bytes;
        self.next = self.next.wrapping_add(1);
        self.sent.push_back(packet);
    }

    pub fn acknowledge(&mut self, packet: Packet<'_>, now: u64) -> Option<Acknowledgment> {
        let ack = packet.header.ack;
        let advance = ack.wrapping_sub(self.last_ack);
        let outstanding = self.next.wrapping_sub(self.last_ack);
        if advance >= outstanding {
            return None;
        }
        self.duplicates = if advance == 0 {
            self.duplicates.saturating_add(1)
        } else {
            0
        };
        self.last_ack = ack;
        let mut result = Acknowledgment::default();
        let mut selective = Vec::new();
        self.sent.retain(|sent| {
            if !packet.acknowledges(sent.seq) {
                return true;
            }
            let distance = sent.seq.wrapping_sub(ack);
            if (2..=1024).contains(&distance) && selective.len() < 128 {
                selective.push(distance);
            }
            result.bytes += sent.payload.len();
            if sent.tries == 0 {
                result.rtt = Some(now.saturating_sub(sent.at));
                if sent.mtu_probe {
                    result.probe = Some(sent.payload.len());
                }
            }
            result.fin |= sent.kind == PacketKind::Fin;
            false
        });
        self.bytes -= result.bytes;
        self.in_flight -= result.bytes;
        let mut marked = 0;
        for sent in self.sent.iter_mut().filter(|sent| sent.tries == 0) {
            let distance = sent.seq.wrapping_sub(ack);
            let lost = selective.iter().filter(|&&a| a > distance).take(3).count() == 3;
            if lost || (marked == 0 && self.duplicates == 3) {
                sent.fast_resend = true;
                marked += 1;
                if marked == MAX_FAST_RESENDS {
                    break;
                }
            }
        }
        Some(result)
    }
}
