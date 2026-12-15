//! Tracker counters belong to a tier, never to the on-disk resume record.
use super::{AnnounceEvent, Announcer, DueAnnounce, InfoHash, Tier, TierKey};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Transfer {
    pub(crate) uploaded: u64,
    pub(crate) downloaded: u64,
    pub(crate) corrupt: u64,
}

impl Announcer {
    fn transfers(&mut self, hash: InfoHash) -> impl Iterator<Item = &mut Transfer> {
        let key = |tier| TierKey {
            info_hash: hash,
            tier,
        };
        self.tiers
            .range_mut(key(0)..=key(u32::MAX))
            .map(|(_, t)| &mut t.bytes)
    }

    pub(crate) fn upload(&mut self, hash: InfoHash, n: u64) {
        for b in self.transfers(hash) {
            b.uploaded = b.uploaded.saturating_add(n);
        }
    }

    // Peer payload only. Webseed traffic stays in local statistics.
    pub(crate) fn download(&mut self, hash: InfoHash, n: u64) {
        for b in self.transfers(hash) {
            b.downloaded = b.downloaded.saturating_add(n);
        }
    }

    pub(crate) fn corrupt(&mut self, hash: InfoHash, n: u64) {
        for b in self.transfers(hash) {
            b.downloaded = b.downloaded.saturating_sub(n);
            b.corrupt = b.corrupt.saturating_add(n);
        }
    }
}

impl Tier {
    pub(super) fn accept_transfer(&mut self, request: &DueAnnounce) {
        if request.event == AnnounceEvent::Stopped {
            // Retain bytes written after the stop was dispatched (rapid resume).
            let b = &mut self.bytes;
            b.uploaded = b.uploaded.saturating_sub(request.bytes.uploaded);
            b.downloaded = b.downloaded.saturating_sub(request.bytes.downloaded);
            b.corrupt = b.corrupt.saturating_sub(request.bytes.corrupt);
        }
    }
}
