#![forbid(unsafe_code)]

//! Bounded handling of BEP 9 metadata errors, stalls, and post-install setup.

use super::retry::peer_meta_size;
use super::*;
use crate::torrent::storage_loc::{set_file_priorities, set_files_wanted};

/// Local install failures tolerated before a torrent stops re-downloading metadata.
const MAX_METADATA_FAILURES: u8 = 3;
/// Monotonic milliseconds without new metadata pieces before a stalled download is evicted.
const METADATA_STALL_MS: u64 = 30_000;

impl SessionActor {
    pub(in crate::session::actor) fn peer_metadata_size(
        &self,
        peer: PeerConnectionId,
    ) -> Option<u32> {
        peer_meta_size(&self.network.book, peer)
    }

    pub(in crate::session::actor) fn seed_metadata_from_peer(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        now_ms: u64,
    ) {
        if self.network.metadata.contains_key(&torrent) || self.work.torrent_jobs.contains(&torrent)
        {
            return;
        }
        let Some(size) = self.peer_metadata_size(peer) else {
            return;
        };
        let Some(entry) = self.inbox.state.torrents.torrents.get(&torrent) else {
            return;
        };
        if !accepts_wire(entry) || entry.torrent.has_metadata() {
            return;
        }
        let Some(magnet) = self.inbox.state.magnets.get(&entry.torrent.info_hash) else {
            return;
        };
        if let Ok(dl) = MagnetDownload::new_at(magnet.clone(), size as usize, now_ms) {
            self.network.metadata.insert(torrent, (size, dl));
        }
    }

    pub(in crate::session::actor) fn prune_stalled_metadata(&mut self, now_ms: u64) {
        let torrents = &self.inbox.state.torrents.torrents;
        self.network.metadata.retain(|id, _| {
            torrents
                .get(id)
                .is_some_and(|e| accepts_wire(e) && !e.torrent.has_metadata())
        });
        let book = &self.network.book;
        let has_meta_peer = |tid| {
            book.torrent_peers(tid)
                .iter()
                .any(|&pid| peer_meta_size(book, pid).is_some())
        };
        let stalled: Vec<_> = self
            .network
            .metadata
            .iter()
            .filter(|&(&tid, (_, dl))| {
                dl.is_stalled(now_ms, METADATA_STALL_MS) && has_meta_peer(tid)
            })
            .map(|(&tid, &(size, _))| (tid, size))
            .collect();
        for (tid, size) in stalled {
            self.network.metadata.remove(&tid);
            self.disconnect_metadata_size(tid, size, DisconnectReason::IdleTimeout);
        }
    }

    pub(in crate::session::actor) fn request_metadata(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        options: WireOptions,
        now: u64,
    ) -> Result<(), EngineError> {
        let (current, peer_size) = (
            self.inbox.seams.clock.now_unix(),
            self.peer_metadata_size(peer),
        );
        let Some((_, dl)) = self
            .network
            .metadata
            .get_mut(&torrent)
            .filter(|(s, _)| peer_size == Some(*s))
        else {
            return Ok(());
        };
        let Some(piece) = dl.next_request(current).and_then(|p| u32::try_from(p).ok()) else {
            return Ok(());
        };
        self.send_metadata_msg(peer, UtMetadata::Request { piece }, options, now)
    }

    pub(super) fn restart_metadata(&mut self, key: MetadataKey) {
        let now_ms = self.now_utp();
        if let Some(magnet) = self.inbox.state.magnets.get(&key.hash)
            && let Ok(dl) = MagnetDownload::new_at(magnet.clone(), key.size as usize, now_ms)
        {
            self.network.metadata.insert(key.torrent, (key.size, dl));
        }
    }

    pub(super) fn on_metadata_install_error(
        &mut self,
        key: MetadataKey,
        download: &MagnetDownload,
        error: &TorrentError,
    ) {
        match error {
            TorrentError::MetadataHashMismatch => {
                log::debug!("metadata hash mismatch from remote peer(s): {error}");
                let contributors = download.contributors();
                let sole_ip = contributors
                    .first()
                    .map(|&(_, ip)| ip)
                    .filter(|ip| contributors.iter().all(|&(_, other)| other == *ip));
                if let Some(ip) = sole_ip {
                    self.strike_ip(ip, StrikeReason::Metadata);
                }
                for &(pid, _) in contributors {
                    self.disconnect_with(PeerConnectionId(pid), DisconnectReason::ProtocolError);
                }
                if contributors.is_empty() {
                    if let Some(peer) = key.peer {
                        self.disconnect_with(peer, DisconnectReason::ProtocolError);
                    } else {
                        self.disconnect_metadata_size(
                            key.torrent,
                            key.size,
                            DisconnectReason::ProtocolError,
                        );
                    }
                }
            }
            TorrentError::InvalidMetadata(_) => {
                log::warn!("hash-valid metadata rejected locally: {error}");
                self.fail_metadata_torrent(key, error);
            }
            _ => {
                log::debug!("metadata local install failed: {error}");
                self.note_metadata_failure(key, error);
            }
        }
    }

    fn disconnect_metadata_size(
        &mut self,
        torrent: TorrentId,
        bad_size: u32,
        reason: DisconnectReason,
    ) {
        let peers: Vec<_> = self
            .network
            .book
            .torrent_peers(torrent)
            .iter()
            .copied()
            .filter(|&pid| self.peer_metadata_size(pid) == Some(bad_size))
            .collect();
        for peer in peers {
            self.disconnect_with(peer, reason);
        }
    }

    /// Record one transient local install failure; past the cap, fail the torrent cleanly.
    fn note_metadata_failure(&mut self, key: MetadataKey, error: &TorrentError) -> bool {
        let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&key.torrent) else {
            return false;
        };
        entry.flags.metadata_failures = entry.flags.metadata_failures.saturating_add(1);
        if entry.flags.metadata_failures <= MAX_METADATA_FAILURES {
            return false;
        }
        self.fail_metadata_torrent(key, error);
        true
    }

    fn fail_metadata_torrent(&mut self, key: MetadataKey, error: &TorrentError) {
        let now = self.inbox.seams.clock.now_unix();
        let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&key.torrent) else {
            return;
        };
        let _ = entry.stop_entry(now);
        entry.flags.local_error = Some(format!("metadata could not be parsed: {error}"));
        self.network.metadata.remove(&key.torrent);
        self.network
            .manager
            .set_torrent_state(key.torrent, false, false);
        let peers: Vec<_> = self
            .network
            .peers_by_id
            .iter()
            .filter_map(|(&p, &t)| (t == key.torrent).then_some(p))
            .collect();
        peers
            .into_iter()
            .for_each(|p| self.disconnect_with(p, DisconnectReason::StopOrShutdown));
        self.publish(torrent_changed(key.torrent));
    }
}

/// Clear the failure count and apply sequential/file options requested before metadata existed.
pub(super) fn on_installed(entry: &mut TorrentEntry) {
    entry.flags.metadata_failures = 0;
    if let Some(from) = entry.flags.pending_seq_from.take() {
        let count = entry.torrent.blocks.piece_count();
        entry.resume.sequential_download_from_piece = Some(from).filter(|p| *p < count);
    }
    if let Some(opts) = entry.flags.pending_file_options.take() {
        let count = entry.torrent.metainfo.as_ref().map_or(0, |m| m.files.len());
        let valid = |v: Vec<usize>| v.into_iter().filter(|&i| i < count).collect::<Vec<_>>();
        let (unwanted, wanted) = (valid(opts.unwanted), valid(opts.wanted));
        let u =
            !unwanted.is_empty() && matches!(set_files_wanted(entry, &unwanted, false), Ok(true));
        let w = !wanted.is_empty() && matches!(set_files_wanted(entry, &wanted, true), Ok(true));
        if u || w {
            entry.flags.bump_dnd();
        }
        for (files, prio) in [
            (valid(opts.priority_low), -1),
            (valid(opts.priority_normal), 0),
            (valid(opts.priority_high), 1),
        ] {
            if !files.is_empty() && matches!(set_file_priorities(entry, &files, prio), Ok(true)) {
                entry.flags.bump_priority();
            }
        }
    }
}
