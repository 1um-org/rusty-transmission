#![forbid(unsafe_code)]

//! Bounded handling of BEP 9 metadata that downloads fine but fails to parse.

use super::*;

/// Parse failures tolerated before a torrent stops re-downloading metadata.
const MAX_METADATA_FAILURES: u8 = 3;

impl SessionActor {
    /// Record one parse failure; past the cap, stop retrying and surface a local error.
    /// Returns `true` when the metadata download was abandoned.
    pub(super) fn note_metadata_failure(&mut self, key: MetadataKey, error: &TorrentError) -> bool {
        let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&key.torrent) else {
            return false;
        };
        entry.flags.metadata_failures = entry.flags.metadata_failures.saturating_add(1);
        if entry.flags.metadata_failures <= MAX_METADATA_FAILURES {
            return false;
        }
        entry.flags.local_error = Some(format!("metadata could not be parsed: {error}"));
        self.network.metadata.remove(&key.torrent);
        self.network
            .manager
            .set_torrent_state(key.torrent, false, false);
        self.publish(torrent_changed(key.torrent));
        true
    }
}

/// Clear the failure count and apply a sequential start requested before metadata existed.
pub(super) fn on_installed(entry: &mut TorrentEntry) {
    entry.flags.metadata_failures = 0;
    if let Some(from) = entry.flags.pending_seq_from.take() {
        let count = entry.torrent.blocks.piece_count();
        entry.resume.sequential_download_from_piece = Some(from).filter(|p| *p < count);
    }
}
