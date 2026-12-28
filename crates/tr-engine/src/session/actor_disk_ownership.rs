//! Per-torrent disk job, queued mutation, and move ownership.

use std::collections::BTreeSet;

use crate::torrent::TorrentId;

#[derive(Default)]
pub(in crate::session::actor) struct DiskOwnership {
    torrent_jobs: BTreeSet<TorrentId>,
    /// Torrents selected by queued disk mutations cannot take a new disk job slot.
    mutation_fence: BTreeSet<TorrentId>,
    pending_move_torrents: BTreeSet<TorrentId>,
}

impl DiskOwnership {
    pub(in crate::session::actor) fn slot_taken(&self, id: &TorrentId) -> bool {
        self.job_running(id) || self.fenced(id)
    }

    pub(in crate::session::actor) fn claim_job(&mut self, id: TorrentId) {
        // A running verification may hand its existing slot to its next disk operation.
        debug_assert!(self.job_running(&id) || !self.slot_taken(&id));
        self.torrent_jobs.insert(id);
    }

    pub(in crate::session::actor) fn release_job(&mut self, id: &TorrentId) {
        self.torrent_jobs.remove(id);
    }

    pub(in crate::session::actor) fn job_running(&self, id: &TorrentId) -> bool {
        self.torrent_jobs.contains(id)
    }

    pub(in crate::session::actor) fn has_jobs(&self) -> bool {
        !self.torrent_jobs.is_empty()
    }

    pub(in crate::session::actor) fn fence(&mut self, ids: impl IntoIterator<Item = TorrentId>) {
        self.mutation_fence.extend(ids);
    }

    pub(in crate::session::actor) fn clear_fences(&mut self) {
        self.mutation_fence.clear();
    }

    pub(in crate::session::actor) fn fenced(&self, id: &TorrentId) -> bool {
        self.mutation_fence.contains(id)
    }

    pub(in crate::session::actor) fn begin_move(&mut self, id: TorrentId) {
        self.pending_move_torrents.insert(id);
    }

    pub(in crate::session::actor) fn end_move(&mut self, id: &TorrentId) {
        self.pending_move_torrents.remove(id);
    }

    pub(in crate::session::actor) fn moving(&self, id: &TorrentId) -> bool {
        self.pending_move_torrents.contains(id)
    }

    pub(in crate::session::actor) fn jobs(&self) -> impl Iterator<Item = &TorrentId> {
        self.torrent_jobs.iter()
    }

    pub(in crate::session::actor) fn moves(&self) -> impl ExactSizeIterator<Item = &TorrentId> {
        self.pending_move_torrents.iter()
    }
}
