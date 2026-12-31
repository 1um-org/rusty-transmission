//! Transmit-side queue and acknowledgment tracking.

use std::collections::VecDeque;

use bytes::Bytes;

use crate::peer::utp::pkt::{Packet, PacketKind};
use crate::peer::utp::reorder::MAX_SEQUENCE_WINDOW;

const MAX_FAST_RESENDS: usize = 4;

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
        }
    }

    pub const fn bytes(&self) -> usize {
        self.bytes
    }
    pub const fn in_flight(&self) -> usize {
        self.in_flight
    }
    /// Estimated container overhead bytes (excluding payload bytes counted in `bytes()`).
    pub fn overhead_bytes(&self) -> usize {
        self.sent
            .capacity()
            .saturating_mul(std::mem::size_of::<SentPacket>())
            .saturating_add(
                self.queued
                    .capacity()
                    .saturating_mul(std::mem::size_of::<Bytes>()),
            )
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
        let duplicate_state =
            !self.sent.is_empty() && advance == 0 && packet.header.kind == PacketKind::State;
        if advance != 0 {
            self.duplicates = 0;
        } else if duplicate_state {
            self.duplicates = self.duplicates.saturating_add(1);
        }
        let third_duplicate = duplicate_state && self.duplicates == 3;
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
            // Duplicate ACKs only speak for the first unacked packet, even once it was resent.
            if lost || (third_duplicate && distance == 1) {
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
