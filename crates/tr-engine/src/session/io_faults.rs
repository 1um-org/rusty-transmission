//! Classification of disk faults recorded on a torrent's local error.

use crate::torrent::state::TorrentEntry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum IoFault {
    Read,
    Write,
    Verify,
    Layout,
}

impl IoFault {
    pub(super) const fn index(self) -> usize {
        self as usize
    }
    const fn label(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Verify => "verify",
            Self::Layout => "layout",
        }
    }
}

/// Stops the torrent and stores a local error; returns the message recorded.
pub(super) fn record_io_fault(
    entry: &mut TorrentEntry,
    fault: IoFault,
    detail: &str,
    now: i64,
) -> String {
    let message = format!("{} error: {detail}", fault.label());
    log::warn!("torrent {}: {message}", entry.torrent.id.0);
    if let Err(error) = entry.stop_entry(now) {
        log::warn!(
            "torrent {}: stop after fault failed: {error}",
            entry.torrent.id.0
        );
    }
    entry.flags.local_error = Some(message.clone());
    entry.flags.mark_dirty(&mut entry.torrent);
    entry.torrent.mark_changed(now);
    message
}
