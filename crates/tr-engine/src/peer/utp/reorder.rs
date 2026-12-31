//! Sequence-space receive reordering and transmit acknowledgment tracking.

use std::collections::{BTreeMap, VecDeque};

use bytes::Bytes;

use crate::seams::UtpRxDropReason;

pub const RECEIVE_WINDOW: usize = 256 * 1024;
pub(super) const MAX_SEQUENCE_WINDOW: usize = 1024;
const MAX_OOO_SMALL_PACKETS: usize = 64;
const MAX_OOO_PACKETS: usize = 264;
const SMALL_OOO_PAYLOAD: usize = 512;
// 8-byte SACK (62 OOO packets) cuts RTOs 62-100% and lifts 1392B lossy throughput +1-12.6%
// on the deterministic utp_loopback benchmark with 0% loopback regression.
const SACK_BYTES: usize = 8;
const SACK_BITS: usize = SACK_BYTES * 8 - 2;

/// Fixed-capacity BEP 29 SACK bitmask covering up to `SACK_BITS` out-of-order packets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SackMask([u8; SACK_BYTES]);

impl SackMask {
    /// Returns the shortest 4-byte-aligned prefix covering all set bits (4 or 8 bytes).
    pub fn as_slice(&self) -> &[u8] {
        let [_, _, _, _, hi @ ..] = self.0;
        if hi == [0; 4] {
            self.0.get(..4).unwrap_or(&self.0)
        } else {
            &self.0
        }
    }
}

impl PartialEq<[u8; 4]> for SackMask {
    fn eq(&self, other: &[u8; 4]) -> bool {
        let [a, b, c, d, e, f, g, h] = self.0;
        [a, b, c, d] == *other && [e, f, g, h] == [0; 4]
    }
}

/// Result of offering a packet to the receive queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Insert {
    Accepted,
    /// Benign: already received, ended, or an empty/redundant packet.
    Duplicate,
    /// Valid packet discarded for lack of window, room or reorder slots.
    Dropped(UtpRxDropReason),
}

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
    /// Estimated container overhead bytes (excluding payload bytes counted in `bytes()`).
    pub fn overhead_bytes(&self) -> usize {
        self.pending
            .len()
            .saturating_mul(std::mem::size_of::<(u16, Bytes)>())
            .saturating_add(
                self.ready
                    .capacity()
                    .saturating_mul(std::mem::size_of::<Bytes>()),
            )
            .saturating_add(
                self.delivered
                    .capacity()
                    .saturating_mul(std::mem::size_of::<usize>()),
            )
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

    #[cfg(test)]
    pub fn insert(&mut self, seq: u16, payload: &[u8], fin: bool, global_room: usize) -> Insert {
        self.insert_bytes(seq, Bytes::copy_from_slice(payload), fin, global_room)
    }

    pub fn insert_bytes(
        &mut self,
        seq: u16,
        payload: Bytes,
        fin: bool,
        global_room: usize,
    ) -> Insert {
        let ahead = usize::from(seq.wrapping_sub(self.next));
        if self.ended
            || (!fin && payload.is_empty())
            || (fin && self.fin.is_some())
            || self.pending.contains_key(&seq)
            || (ahead >= MAX_SEQUENCE_WINDOW
                && usize::from(self.next.wrapping_sub(seq)) <= MAX_SEQUENCE_WINDOW)
        {
            return Insert::Duplicate;
        }
        if ahead >= MAX_SEQUENCE_WINDOW || payload.len() > self.window() {
            return Insert::Dropped(UtpRxDropReason::Window);
        }
        if payload.len() > global_room {
            return Insert::Dropped(UtpRxDropReason::Space);
        }
        if seq != self.next {
            if self.pending.len() >= MAX_OOO_PACKETS {
                return Insert::Dropped(UtpRxDropReason::Reorder);
            }
            if payload.len() < SMALL_OOO_PAYLOAD
                && self
                    .pending
                    .values()
                    .filter(|p| p.len() < SMALL_OOO_PAYLOAD)
                    .count()
                    >= MAX_OOO_SMALL_PACKETS
            {
                return Insert::Dropped(UtpRxDropReason::Reorder);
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
        Insert::Accepted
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

    pub fn sack(&self) -> SackMask {
        let mut mask = [0; SACK_BYTES];
        for seq in self.pending.keys() {
            let bit = usize::from(seq.wrapping_sub(self.next.wrapping_add(1)));
            if bit < SACK_BITS
                && let Some(byte) = mask.get_mut(bit / 8)
            {
                *byte |= 1 << (bit % 8);
            }
        }
        SackMask(mask)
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
