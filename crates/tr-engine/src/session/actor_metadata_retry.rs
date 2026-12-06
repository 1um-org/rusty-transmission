#![forbid(unsafe_code)]

//! Tick-driven metadata retry, size voting, and 0%-progress majority re-seeding.

use std::collections::BTreeMap;

use tr_codec::metainfo::magnet::is_valid_metadata_size;

use super::*;

impl SessionActor {
    /// Retry finalization of fully staged metadata that an earlier refused reserve left behind.
    pub(in crate::session) fn retry_completed_metadata(&mut self) {
        let ready: Vec<_> = self
            .network
            .metadata
            .iter()
            .filter(|(_, (_, d))| d.percent() >= 1.0)
            .map(|(&t, &(size, _))| (t, size))
            .collect();
        for (torrent, size) in ready {
            let entry = self.inbox.state.torrents.torrents.get(&torrent);
            let Some(entry) = entry.filter(|e| accepts_wire(e) && !e.torrent.has_metadata()) else {
                continue;
            };
            if self.work.torrent_jobs.contains(&torrent) || self.work.admit().is_err() {
                continue;
            }
            let peer =
                (self.network.peers_by_id.iter()).find_map(|(&p, &t)| (t == torrent).then_some(p));
            let (hash, generation) = (entry.torrent.info_hash, entry.torrent.verify_generation);
            let key = MetadataKey {
                peer,
                torrent,
                hash,
                generation,
                size,
            };
            if let Err(error) = self.submit_metadata(torrent, key) {
                log::debug!("metadata retry failed: {error}");
            }
        }
    }

    pub(super) fn submit_metadata(
        &mut self,
        torrent: TorrentId,
        key: MetadataKey,
    ) -> Result<bool, EngineError> {
        if self.work.admit().is_err() {
            return Ok(true);
        }
        let dir = self.inbox.state.dirs.torrents.try_clone()?;
        let Some((_, download)) = self.network.metadata.remove(&torrent) else {
            return Ok(false);
        };
        let submitted = self.work.disk(
            DiskJobKind::DurableWrite,
            move || finalize(download, key, &dir),
            move |result| {
                let done = MetadataInstallDone { key, result };
                Completion::Metadata(Box::new(MetadataDiskDone::Install(Box::new(done))))
            },
        );
        if let Err(error) = submitted {
            log::debug!("metadata finalization deferred: {error}");
            self.restart_metadata(key);
            return Ok(true);
        }
        self.work.torrent_jobs.insert(torrent);
        Ok(false)
    }

    pub(in crate::session::actor) fn tick_metadata_requests(
        &mut self,
        options: WireOptions,
        ms: u64,
    ) {
        let (net, jobs) = (&self.network, &self.work.torrent_jobs);
        let swaps: Vec<_> = net
            .metadata
            .iter()
            .filter(|&(&tid, (_, dl))| !jobs.contains(&tid) && dl.percent() == 0.0)
            .filter_map(|(&tid, &(cur, _))| {
                let sizes = net
                    .book
                    .torrent_peers(tid)
                    .iter()
                    .filter_map(|&p| peer_meta_size(&net.book, p));
                strict_majority_metadata_size(sizes)
                    .filter(|&sz| sz != cur)
                    .map(|sz| (tid, sz))
            })
            .collect();
        for (tid, size) in swaps {
            self.insert_metadata_download(tid, size, ms);
        }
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
            if let Some(size) = majority_metadata_size(sizes) {
                self.insert_metadata_download(tid, size, ms);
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

    fn insert_metadata_download(&mut self, tid: TorrentId, size: u32, now_ms: u64) {
        let magnet = self
            .inbox
            .state
            .torrents
            .torrents
            .get(&tid)
            .and_then(|e| self.inbox.state.magnets.get(&e.torrent.info_hash));
        if let Some(m) = magnet
            && let Ok(dl) = MagnetDownload::new_at(m.clone(), size as usize, now_ms)
        {
            self.network.metadata.insert(tid, (size, dl));
        }
    }
}

pub(super) fn peer_meta_size(
    book: &crate::session::on_peer::PeerBook,
    peer: PeerConnectionId,
) -> Option<u32> {
    let active = book.get(peer)?;
    let has_ut = active
        .wire
        .remote_extensions
        .ut_metadata
        .is_some_and(|id| id != 0);
    has_ut
        .then(|| active.wire.remote_metadata_size())
        .flatten()
        .filter(|&sz| is_valid_metadata_size(sz as usize))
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

fn strict_majority_metadata_size(sizes: impl IntoIterator<Item = u32>) -> Option<u32> {
    let mut votes: BTreeMap<u32, usize> = BTreeMap::new();
    let mut total = 0usize;
    for size in sizes {
        *votes.entry(size).or_default() += 1;
        total += 1;
    }
    votes
        .into_iter()
        .find(|&(_, count)| count.saturating_mul(2) > total)
        .map(|(size, _)| size)
}

#[cfg(test)]
mod tests {
    use super::{majority_metadata_size, strict_majority_metadata_size};

    #[test]
    fn majority_vote_picks_plurality_and_breaks_ties_deterministically() {
        assert_eq!(majority_metadata_size([]), None);
        assert_eq!(majority_metadata_size([2048]), Some(2048));
        assert_eq!(majority_metadata_size([100, 4096, 4096]), Some(4096));
        assert_eq!(majority_metadata_size([32_768, 512]), Some(512));
        assert_eq!(majority_metadata_size([512, 32_768]), Some(512));
    }

    #[test]
    fn strict_majority_requires_over_half_of_connected_votes() {
        assert_eq!(strict_majority_metadata_size([]), None);
        assert_eq!(strict_majority_metadata_size([2048]), Some(2048));
        assert_eq!(strict_majority_metadata_size([100, 4096]), None);
        assert_eq!(strict_majority_metadata_size([100, 100, 4096, 4096]), None);
        assert_eq!(strict_majority_metadata_size([100, 4096, 8192]), None);
        assert_eq!(strict_majority_metadata_size([100, 4096, 4096]), Some(4096));
        assert_eq!(
            strict_majority_metadata_size([100, 100, 4096, 4096, 4096]),
            Some(4096)
        );
    }
}
