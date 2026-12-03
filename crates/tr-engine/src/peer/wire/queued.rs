#![forbid(unsafe_code)]

use bytes::Bytes;

use super::delivery::Delivery;

pub(super) struct QueuedFrame {
    pub(super) header: Bytes,
    pub(super) piece: Bytes,
    pub(super) delivery: Delivery,
}

impl QueuedFrame {
    pub(super) fn len(&self) -> usize {
        self.header.len() + self.piece.len()
    }

    /// Only piece payloads reserve from the shared ledger; control frames are exempt.
    pub(super) fn credited(&self) -> bool {
        !self.piece.is_empty()
    }

    pub(super) fn credit_len(&self) -> usize {
        if self.credited() { self.len() } else { 0 }
    }
}
