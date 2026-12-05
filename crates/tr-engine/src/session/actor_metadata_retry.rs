#![forbid(unsafe_code)]

//! Tick-driven retry of completed metadata whose finalization was refused.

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
}
