#![forbid(unsafe_code)]

//! Bounded handling of BEP 9 metadata that downloads fine but fails to parse.

use std::collections::BTreeMap;

use super::*;
use crate::torrent::storage_loc::{set_file_priorities, set_files_wanted};

/// Local install failures tolerated before a torrent stops re-downloading metadata.
const MAX_METADATA_FAILURES: u8 = 3;
/// Seconds without new metadata pieces before a partial/empty download is evicted.
const METADATA_STALL_SECS: i64 = 30;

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
        now_unix: i64,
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
        if let Ok(dl) = MagnetDownload::new_at(magnet.clone(), size as usize, now_unix) {
            self.network.metadata.insert(torrent, (size, dl));
        }
    }

    pub(in crate::session::actor) fn prune_stalled_metadata(&mut self) {
        let now_unix = self.inbox.seams.clock.now_unix();
        let torrents = &self.inbox.state.torrents.torrents;
        self.network.metadata.retain(|id, _| {
            torrents
                .get(id)
                .is_some_and(|e| accepts_wire(e) && !e.torrent.has_metadata())
        });
        let stalled: Vec<_> = self
            .network
            .metadata
            .iter()
            .filter(|(_, (_, dl))| dl.is_stalled(now_unix, METADATA_STALL_SECS))
            .map(|(&tid, &(size, _))| (tid, size))
            .collect();
        for (tid, size) in stalled {
            self.network.metadata.remove(&tid);
            self.punish_metadata_size(tid, size);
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
        let now_unix = self.inbox.seams.clock.now_unix();
        if let Some(magnet) = self.inbox.state.magnets.get(&key.hash)
            && let Ok(dl) = MagnetDownload::new_at(magnet.clone(), key.size as usize, now_unix)
        {
            self.network.metadata.insert(key.torrent, (key.size, dl));
        }
    }

    pub(in crate::session::actor) fn tick_metadata_requests(
        &mut self,
        options: WireOptions,
        ms: u64,
    ) {
        let now_unix = self.inbox.seams.clock.now_unix();
        let (st, net, jobs) = (&self.inbox.state, &self.network, &self.work.torrent_jobs);
        let unseeded: Vec<_> = net
            .book
            .active_torrents()
            .filter(|tid| {
                !net.metadata.contains_key(tid)
                    && !jobs.contains(tid)
                    && st.torrents.torrents.get(tid).is_some_and(|e| {
                        accepts_wire(e)
                            && !e.torrent.has_metadata()
                            && st.magnets.contains_key(&e.torrent.info_hash)
                    })
            })
            .collect();
        for tid in unseeded {
            let peers = self.network.book.torrent_peers(tid);
            let sizes = peers.iter().filter_map(|&p| self.peer_metadata_size(p));
            let Some(size) = majority_metadata_size(sizes) else {
                continue;
            };
            let magnet = self
                .inbox
                .state
                .torrents
                .torrents
                .get(&tid)
                .and_then(|e| self.inbox.state.magnets.get(&e.torrent.info_hash));
            if let Some(m) = magnet
                && let Ok(dl) = MagnetDownload::new_at(m.clone(), size as usize, now_unix)
            {
                self.network.metadata.insert(tid, (size, dl));
            }
        }
        if self.network.metadata.is_empty() {
            return;
        }
        let book = &self.network.book;
        let meta_peers: Vec<_> = self
            .network
            .metadata
            .iter()
            .flat_map(|(&tid, &(sz, _))| {
                book.torrent_peers(tid).iter().filter_map(move |&pid| {
                    (peer_meta_size(book, pid) == Some(sz)).then_some((tid, pid))
                })
            })
            .collect();
        for (tid, peer) in meta_peers {
            let _ = self.request_metadata(peer, tid, options, ms);
        }
    }

    pub(super) fn on_metadata_install_error(
        &mut self,
        key: MetadataKey,
        download: &MagnetDownload,
        error: &TorrentError,
    ) {
        if !matches!(error, TorrentError::InvalidMetadata(_)) {
            log::debug!("metadata local install failed: {error}");
            self.note_metadata_failure(key, error);
            return;
        }
        log::debug!("metadata rejected from remote peer(s): {error}");
        let contributors = download.contributors();
        let mut punished_key = false;
        for &(pid, ip) in contributors {
            let peer = PeerConnectionId(pid);
            punished_key |= key.peer == Some(peer);
            self.strike_ip(ip);
            self.disconnect(peer);
        }
        if !punished_key && let Some(peer) = key.peer {
            self.strike_peer(peer);
            self.disconnect(peer);
        } else if contributors.is_empty() && key.peer.is_none() {
            self.punish_metadata_size(key.torrent, key.size);
        }
    }

    fn punish_metadata_size(&mut self, torrent: TorrentId, bad_size: u32) {
        let culprits: Vec<_> = self
            .network
            .book
            .torrent_peers(torrent)
            .iter()
            .copied()
            .filter(|&pid| {
                self.network
                    .book
                    .get(pid)
                    .is_some_and(|p| p.wire.remote_metadata_size() == Some(bad_size))
            })
            .collect();
        for peer in culprits {
            self.strike_peer(peer);
            self.disconnect(peer);
        }
    }

    /// Record one local install failure; past the cap, stop retrying and surface a local error.
    fn note_metadata_failure(&mut self, key: MetadataKey, error: &TorrentError) -> bool {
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

fn peer_meta_size(book: &crate::session::on_peer::PeerBook, peer: PeerConnectionId) -> Option<u32> {
    let active = book.get(peer)?;
    let has_ut = active
        .wire
        .remote_extensions
        .ut_metadata
        .is_some_and(|id| id != 0);
    has_ut.then(|| active.wire.remote_metadata_size()).flatten()
}

fn majority_metadata_size(sizes: impl IntoIterator<Item = u32>) -> Option<u32> {
    let mut votes: BTreeMap<u32, usize> = BTreeMap::new();
    for size in sizes {
        *votes.entry(size).or_default() += 1;
    }
    votes
        .into_iter()
        .max_by(|&(sa, ca), &(sb, cb)| ca.cmp(&cb).then_with(|| sb.cmp(&sa)))
        .map(|(size, _)| size)
}

#[cfg(test)]
mod tests {
    use super::majority_metadata_size;

    #[test]
    fn majority_vote_picks_plurality_and_breaks_ties_deterministically() {
        assert_eq!(majority_metadata_size([]), None);
        assert_eq!(majority_metadata_size([2048]), Some(2048));
        assert_eq!(majority_metadata_size([100, 4096, 4096]), Some(4096));
        assert_eq!(majority_metadata_size([32_768, 512]), Some(512));
        assert_eq!(majority_metadata_size([512, 32_768]), Some(512));
    }
}
