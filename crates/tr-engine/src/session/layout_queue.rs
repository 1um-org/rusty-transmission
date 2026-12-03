//! Bounded FIFO of torrents waiting for disk layout preparation.

use std::collections::{BTreeSet, VecDeque};

use crate::torrent::TorrentId;

pub(super) struct LayoutQueue {
    pending: VecDeque<TorrentId>,
    in_flight: BTreeSet<TorrentId>,
    max_in_flight: usize,
}

impl LayoutQueue {
    pub(super) fn new(max_in_flight: usize) -> Self {
        Self {
            pending: VecDeque::new(),
            in_flight: BTreeSet::new(),
            max_in_flight: max_in_flight.max(1),
        }
    }

    /// Queues `id` unless it is already pending or in flight.
    pub(super) fn enqueue(&mut self, id: TorrentId) -> bool {
        if self.in_flight.contains(&id) || self.pending.contains(&id) {
            return false;
        }
        self.pending.push_back(id);
        true
    }

    /// Pops the oldest pending id while capacity remains, marking it in flight.
    pub(super) fn pop_ready(&mut self) -> Option<TorrentId> {
        if self.in_flight.len() >= self.max_in_flight {
            return None;
        }
        let id = self.pending.pop_front()?;
        self.in_flight.insert(id);
        Some(id)
    }

    pub(super) fn complete(&mut self, id: TorrentId) {
        self.in_flight.remove(&id);
    }

    pub(super) fn remove(&mut self, id: TorrentId) {
        self.pending.retain(|&queued| queued != id);
        self.in_flight.remove(&id);
    }

    pub(super) fn is_empty(&self) -> bool {
        self.pending.is_empty() && self.in_flight.is_empty()
    }
}
