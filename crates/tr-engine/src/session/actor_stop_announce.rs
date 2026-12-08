//! Stopped announces for torrents about to be removed, and the undo when removal fails.

use std::time::Duration;

use tr_codec::InfoHash;

use super::SessionActor;
use super::actor_discovery::{Dispatched, TrackerJob};
use crate::discovery::announcer::{AnnounceEvent, Upkeep};
use crate::disk::lock::{SyncBatchReport, sync_file_and_dir, sync_files_and_dir};
use crate::error::EngineError;
use crate::torrent::TorrentState;

pub(super) struct DuplicateSyncDone {
    name: String,
    reply: crate::session::Reply<tr_codec::json::Value>,
    out: Result<tr_codec::json::Value, EngineError>,
    sync: Result<(), EngineError>,
}

pub(super) fn torrent_sync_backoff(failures: u32) -> Duration {
    match failures {
        0 => Duration::ZERO,
        1 => Duration::from_millis(500),
        2 => Duration::from_secs(2),
        3 => Duration::from_secs(10),
        _ => Duration::from_secs(60),
    }
}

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
        let now = Dispatched::pending();
        for job in due
            .scrapes
            .into_iter()
            .map(|s| TrackerJob::Scrape(s, now))
            .chain(
                due.announces
                    .into_iter()
                    .map(|a| TrackerJob::Announce(a, now)),
            )
        {
            self.dispatch_tracker(job);
        }
    }

    pub(super) fn flush_pending_torrent_syncs(&mut self, now: tokio::time::Instant) {
        if self.work.closing
            || self.work.syncing_torrents != 0
            || self.work.saving
            || (self.inbox.state.pending_sync_torrents.is_empty() && !self.work.pending_sync_dir)
            || self.work.sync_retry_at.is_some_and(|at| now < at)
            || self.work.admit().is_err()
        {
            return;
        }
        let dir = match self.inbox.state.dirs.torrents.try_clone() {
            Ok(dir) => dir,
            Err(error) => {
                log::warn!("Cloning torrents dir for sync failed: {error}");
                self.bump_sync_backoff();
                return;
            }
        };
        let names: Vec<String> = std::mem::take(&mut self.inbox.state.pending_sync_torrents)
            .into_iter()
            .collect();
        let was_dir = std::mem::take(&mut self.work.pending_sync_dir);
        let (backup, queued) = (names.clone(), names.clone());
        let res = self.work.disk(
            crate::disk::DiskJobKind::DurableWrite,
            move || sync_files_and_dir(&dir, &names),
            |out| {
                let report = match out {
                    Ok(report) => report,
                    Err(err) => SyncBatchReport {
                        failed: queued,
                        dir_failed: true,
                        error: Some(err),
                    },
                };
                super::Completion::TorrentSync(report)
            },
        );
        if res.is_ok() {
            self.work.syncing_torrents += 1;
        } else {
            self.inbox.state.pending_sync_torrents.extend(backup);
            self.work.pending_sync_dir |= was_dir;
        }
    }

    fn bump_sync_backoff(&mut self) {
        self.work.sync_failures = self.work.sync_failures.saturating_add(1);
        let failures = &mut self.tel().sync_failures_total;
        *failures = failures.saturating_add(1);
        let delay = torrent_sync_backoff(self.work.sync_failures);
        self.work.sync_retry_at = Some(tokio::time::Instant::now() + delay);
    }

    pub(super) fn apply_torrent_sync_report(
        &mut self,
        report: SyncBatchReport,
        reset_on_clean: bool,
    ) {
        if let Some(error) = report.error {
            log::warn!("Syncing stored torrents failed: {error}");
            self.inbox.state.pending_sync_torrents.extend(report.failed);
            self.work.pending_sync_dir |= report.dir_failed;
            self.bump_sync_backoff();
        } else if reset_on_clean
            || (self.inbox.state.pending_sync_torrents.is_empty() && !self.work.pending_sync_dir)
        {
            self.work.sync_failures = 0;
            self.work.sync_retry_at = None;
        }
    }

    pub(super) fn finish_torrent_sync(&mut self, report: SyncBatchReport) {
        self.work.syncing_torrents = self.work.syncing_torrents.saturating_sub(1);
        self.apply_torrent_sync_report(report, true);
    }

    pub(super) fn sync_duplicate_add(
        &mut self,
        stored_name: String,
        reply: crate::session::Reply<tr_codec::json::Value>,
        out: Result<tr_codec::json::Value, EngineError>,
    ) {
        let dir = match self
            .work
            .admit()
            .and_then(|()| self.inbox.state.dirs.torrents.try_clone())
        {
            Ok(dir) => dir,
            Err(error) => {
                let _ = reply.send(Err(error));
                return;
            }
        };
        let target = stored_name.clone();
        let res = self.work.disk(
            crate::disk::DiskJobKind::DurableWrite,
            move || sync_file_and_dir(&dir, &target),
            move |done| {
                super::Completion::DuplicateSync(Box::new(DuplicateSyncDone {
                    name: stored_name,
                    reply,
                    out,
                    sync: done.and_then(|r| r),
                }))
            },
        );
        if res.is_ok() {
            self.work.syncing_torrents += 1;
        }
    }

    pub(super) fn finish_duplicate_sync(&mut self, done: DuplicateSyncDone) {
        self.work.syncing_torrents = self.work.syncing_torrents.saturating_sub(1);
        match done.sync {
            Ok(()) => {
                self.inbox.state.pending_sync_torrents.remove(&done.name);
                self.work.pending_sync_dir = false;
                if self.inbox.state.pending_sync_torrents.is_empty() {
                    self.work.sync_failures = 0;
                    self.work.sync_retry_at = None;
                }
                let _ = done.reply.send(done.out);
            }
            Err(error) => {
                let _ = done.reply.send(Err(error));
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn torrent_sync_backoff_steps_and_caps() {
        assert_eq!(torrent_sync_backoff(0), Duration::ZERO);
        assert_eq!(torrent_sync_backoff(1), Duration::from_millis(500));
        assert_eq!(torrent_sync_backoff(2), Duration::from_secs(2));
        assert_eq!(torrent_sync_backoff(3), Duration::from_secs(10));
        assert_eq!(torrent_sync_backoff(4), Duration::from_secs(60));
        assert_eq!(torrent_sync_backoff(99), Duration::from_secs(60));
    }

    #[test]
    fn agy01_reset_lpd_clears_lpd_due() {
        let (mut local, h) = (
            crate::session::actor::actor_local::LocalDiscovery::default(),
            InfoHash::from_bytes([7; 20]),
        );
        local.lpd_due.insert(h, 999);
        local.remove_lpd_due(&h);
        assert!(local.lpd_due.is_empty());
        local.lpd_due.insert(h, 999);
        local.reset_lpd();
        assert!(local.lpd_due.is_empty());
    }
}
