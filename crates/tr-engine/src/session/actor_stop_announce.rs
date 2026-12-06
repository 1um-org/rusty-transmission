//! Stopped announces for torrents about to be removed, and the undo when removal fails.

use tr_codec::InfoHash;

use super::SessionActor;
use super::actor_discovery::TrackerJob;
use crate::discovery::announcer::{AnnounceEvent, Upkeep};
use crate::torrent::TorrentState;

impl SessionActor {
    pub(super) fn announce_stopped(&mut self, hashes: &[InfoHash]) {
        self.announce_event(hashes, AnnounceEvent::Stopped);
    }

    /// A failed removal keeps the torrent Running, so its tiers must announce Started again.
    pub(super) fn reannounce_survivors(&mut self, hashes: &[InfoHash]) {
        let torrents = &self.inbox.state.torrents;
        let alive: Vec<_> = hashes
            .iter()
            .filter(|hash| {
                torrents
                    .id_by_hash(hash)
                    .and_then(|id| torrents.torrents.get(&id))
                    .is_some_and(|entry| entry.torrent.state == TorrentState::Running)
            })
            .copied()
            .collect();
        self.announce_event(&alive, AnnounceEvent::Started);
    }

    fn announce_event(&mut self, hashes: &[InfoHash], event: AnnounceEvent) {
        if hashes.is_empty() {
            return;
        }
        let now = self.inbox.seams.clock.now_unix();
        let announcer = &mut self.network.discovery.announcer;
        for hash in hashes {
            announcer.queue_event(*hash, event, now);
        }
        let due = announcer.tick(now);
        self.dispatch_upkeep(due);
    }

    pub(super) fn flush_due_announces(&mut self) {
        let now = self.inbox.seams.clock.now_unix();
        let due = self.network.discovery.announcer.tick(now);
        self.dispatch_upkeep(due);
    }

    pub(super) fn dispatch_upkeep(&mut self, due: Upkeep) {
        for job in due
            .scrapes
            .into_iter()
            .map(TrackerJob::Scrape)
            .chain(due.announces.into_iter().map(TrackerJob::Announce))
        {
            self.dispatch_tracker(job);
        }
    }

    pub(super) fn flush_pending_torrent_syncs(&mut self) {
        if self.work.closing
            || self.work.syncing_torrents != 0
            || self.work.saving
            || self.inbox.state.pending_sync_torrents.is_empty()
            || self.work.admit().is_err()
        {
            return;
        }
        let Ok(dir) = self.inbox.state.dirs.torrents.try_clone() else {
            return;
        };
        let names: Vec<String> = std::mem::take(&mut self.inbox.state.pending_sync_torrents)
            .into_iter()
            .collect();
        let (backup, queued) = (names.clone(), names.clone());
        let res = self.work.disk(
            crate::disk::DiskJobKind::DurableWrite,
            move || {
                let r = crate::disk::lock::sync_files_and_dir(&dir, &names);
                (names, r)
            },
            |out| match out {
                Ok((names, res)) => super::Completion::TorrentSync(names, res),
                Err(err) => super::Completion::TorrentSync(queued, Err(err)),
            },
        );
        if res.is_ok() {
            self.work.syncing_torrents += 1;
        } else {
            self.inbox.state.pending_sync_torrents.extend(backup);
        }
    }

    pub(super) fn finish_torrent_sync(
        &mut self,
        names: Vec<String>,
        res: Result<(), crate::error::EngineError>,
    ) {
        self.work.syncing_torrents = self.work.syncing_torrents.saturating_sub(1);
        if let Err(error) = res {
            log::warn!("Syncing stored torrents failed: {error}");
            self.inbox.state.pending_sync_torrents.extend(names);
        }
    }

    pub(super) fn sync_duplicate_add(
        &mut self,
        reply: crate::session::Reply<tr_codec::json::Value>,
        out: Result<tr_codec::json::Value, crate::error::EngineError>,
    ) {
        let Ok(dir) = self
            .work
            .admit()
            .and_then(|()| self.inbox.state.dirs.torrents.try_clone())
        else {
            let _ = reply.send(Err(super::busy("cannot sync stored torrents")));
            return;
        };
        let names: Vec<String> = std::mem::take(&mut self.inbox.state.pending_sync_torrents)
            .into_iter()
            .collect();
        let (backup, queued) = (names.clone(), names.clone());
        let res = self.work.disk(
            crate::disk::DiskJobKind::DurableWrite,
            move || {
                let r = crate::disk::lock::sync_files_and_dir(&dir, &names);
                (names, r)
            },
            move |done| match done.and_then(|(n, r)| r.map(|()| n)) {
                Ok(_) => {
                    let _ = reply.send(out);
                    super::Completion::TorrentSync(Vec::new(), Ok(()))
                }
                Err(err) => {
                    let msg = err.to_string();
                    let _ = reply.send(Err(err));
                    super::Completion::TorrentSync(queued, Err(std::io::Error::other(msg).into()))
                }
            },
        );
        if res.is_ok() {
            self.work.syncing_torrents += 1;
        } else {
            self.inbox.state.pending_sync_torrents.extend(backup);
        }
    }

    pub(super) fn finish_move_defer(
        &mut self,
        id: crate::torrent::TorrentId,
        run_hook: bool,
        busy: bool,
    ) {
        if !busy {
            self.work.retry_moves.remove(&id);
            return;
        }
        let torrents = &self.inbox.state.torrents.torrents;
        if self.work.closing
            || torrents
                .get(&id)
                .is_some_and(|e| e.flags.local_error.is_some())
        {
            return;
        }
        self.work
            .retry_moves
            .entry(id)
            .and_modify(|(h, _)| *h |= run_hook)
            .or_insert((run_hook, 0));
    }

    /// Verify pre-existing files for freshly installed metadata, keeping the start intent.
    pub(super) fn verify_installed(&mut self, id: crate::torrent::TorrentId, now: i64) {
        let t = &mut self.inbox.state.torrents;
        let auto = t.torrents.get(&id).map(|e| e.flags.start_when_stable);
        if t.request_verify(id, now).is_ok() {
            if let (Some(a), Some(e)) = (auto, t.torrents.get_mut(&id)) {
                e.flags.start_when_stable = a;
            }
            let _ = self.start_verify();
        }
    }
}
