//! Send snapshots and verify chunks to the disk worker pool.

use std::collections::BTreeSet;
use std::path::PathBuf;

use tokio::time::{Instant, timeout_at};

use crate::disk::DiskJobKind;
use crate::disk::lock::{ConfigLock, SyncBatchReport};
use crate::error::EngineError;
use crate::session::listeners::masked_resume;
use crate::session::shutdown::{ShutdownIo, close_session_with_dns, settle_limit, shared_layouts};
use crate::session::{CloseReport, Reply, settings};
use crate::torrent::completion::{Completeness, completeness, paths_equal};
use crate::torrent::{TorrentId, TorrentState};

pub(super) use super::actor_work::Completion;
use super::{SessionActor, actor_work::VerifySlot, busy};

pub(super) struct SaveCompletion {
    returned: Option<Reply<()>>,
    result: Result<SyncBatchReport, EngineError>,
    written: Vec<(TorrentId, u64)>,
    queue_gen: Option<u64>,
    synced_torrents: Vec<String>,
    was_dir: bool,
    settings: bool,
    backup_done: bool,
}

impl SessionActor {
    pub(super) fn save_state(&mut self, reply: &mut Option<Reply<()>>) -> Result<(), EngineError> {
        if self.work.saving {
            return Err(busy("state save already pending"));
        }
        self.work.admit()?;
        self.snapshot_state(reply)?;
        self.work.saving = true;
        Ok(())
    }

    fn snapshot_state(&mut self, returned: &mut Option<Reply<()>>) -> Result<(), EngineError> {
        let settings_dirty = self.inbox.state.settings_dirty;
        let pending = settings_dirty
            .then(|| -> Result<_, EngineError> {
                let (cfg, env) = (self.inbox.config.clone(), self.inbox.seams.env.clone());
                Ok((cfg, self.lock.try_clone()?, env))
            })
            .transpose()?;
        let in_flight = self.in_flight();
        let (st, seams) = (&mut self.inbox.state, &self.inbox.seams);
        let (snapshot, written, queue_gen, synced_torrents) =
            crate::session::listeners::prepare_snapshot(st, seams, &in_flight)?;
        let was_dir = std::mem::take(&mut self.work.pending_sync_dir);
        let job = move || match pending {
            Some((config, lock, env)) => settings::save(&config, &lock, &env)
                .map_or_else(|e| (false, Err(e)), |()| snapshot()),
            None => snapshot(),
        };
        let returned = returned.take();
        let backup = synced_torrents.clone();
        let submit = self.work.disk(DiskJobKind::DurableWrite, job, move |r| {
            let (backup_done, result) = r.unwrap_or_else(|e| (false, Err(e)));
            super::Completion::Save(SaveCompletion {
                returned,
                result,
                written,
                queue_gen,
                synced_torrents,
                was_dir,
                settings: settings_dirty,
                backup_done,
            })
        });
        if submit.is_err() {
            self.inbox.state.pending_sync_torrents.extend(backup);
            self.work.pending_sync_dir |= was_dir;
        }
        submit?;
        self.inbox.state.settings_dirty = false;
        Ok(())
    }

    /// Torrents with a running job, move, or queued writes; their unverified blocks are unsafe.
    fn in_flight(&self) -> BTreeSet<TorrentId> {
        let w = &self.work;
        let a = w.ownership.jobs().chain(w.ownership.moves());
        a.chain(w.pending_pieces.keys()).copied().collect()
    }

    pub(super) fn finish_save(&mut self, finished: SaveCompletion) {
        self.work.saving = false;
        self.inbox.state.backup_bandwidth_groups &= !finished.backup_done;
        let had_sync = !finished.synced_torrents.is_empty() || finished.was_dir;
        let reply = match finished.result {
            Ok(report) => {
                self.clear_written_dirty(&finished.written);
                if let Some(generation) = finished.queue_gen {
                    self.inbox.state.torrents.queue.mark_saved(generation);
                }
                self.apply_torrent_sync_report(report, had_sync);
                Ok(())
            }
            Err(error) => {
                let t = self.tel();
                t.persist_save_failures = t.persist_save_failures.saturating_add(1);
                let st = &mut self.inbox.state;
                st.pending_sync_torrents.extend(finished.synced_torrents);
                self.work.pending_sync_dir |= finished.was_dir;
                st.settings_dirty |= finished.settings;
                Err(error)
            }
        };
        if let Some(returned) = finished.returned {
            let _ = returned.send(reply);
        } else if let Err(error) = reply {
            log::warn!("Periodic session save failed: {error}");
        }
    }

    /// Clears dirty flags only where nothing mutated the torrent while the write was in flight.
    fn clear_written_dirty(&mut self, written: &[(TorrentId, u64)]) {
        let style = settings::save_style(&self.inbox.seams.env);
        let in_flight = self.in_flight();
        for &(id, digest) in written {
            let state = &mut self.inbox.state;
            if let Some(e) = state.torrents.torrents.get_mut(&id)
                && crate::session::listeners::resume_digest(
                    &masked_resume(e, id, &state.cache, &in_flight),
                    style,
                ) == digest
            {
                (e.flags.dirty_resume, e.torrent.dirty) = (false, false);
            }
        }
    }

    pub(super) async fn settle_jobs(&mut self, (limit, deadline): (Instant, Instant)) {
        self.work.http_queue.clear();
        let _ = self.network.http_cancel.send(true);
        self.network.local.cancel_portmap();
        loop {
            let late = Instant::now() >= limit;
            self.work.closing |= late;
            if !self.work.closing {
                self.flush_wire_disk_if_needed(true);
                let idle = self.work.wire_disk_active == 0 && self.work.pending == 0;
                if self.work.pending_pieces.is_empty() || idle {
                    self.work.closing = true;
                }
            }
            let busy = !self.work.closing
                || self.work.dns.is_none()
                || self.work.pending_moves != 0
                || self.work.reloading_blocklist
                || !self.work.pending_adds.is_empty()
                || self.work.ownership.has_jobs()
                || self.work.saving
                || self.work.syncing_torrents != 0
                || self.work.portmap_in_flight != 0;
            if !busy {
                break;
            }
            self.work.disk.pump();
            // Past the limit take only what has arrived, but never write beside a running save.
            let overtime = late && self.work.saving;
            let until = if overtime { deadline } else { limit };
            let Ok(Some(event)) = timeout_at(until, self.work.completed.recv()).await else {
                if late || !self.work.saving {
                    break;
                }
                continue;
            };
            self.work.pending = self.work.pending.saturating_sub(1);
            self.on_completion(event).await;
        }
        while let Ok(Some(_)) = timeout_at(limit, self.work.portmap_unmaps.join_next()).await {}
        self.work.closing = true;
    }
    pub(super) async fn shutdown(mut self, lock: &ConfigLock, at: (Instant, bool)) -> CloseReport {
        let limits = (settle_limit(at.0), at.0);
        self.settle_jobs(limits).await;
        self.drain_deferred_mutations();
        // Building stops may use a quarter of what is left; the rest is for the save.
        let now = Instant::now();
        let stopped = self.prepare_stopped(now + at.0.saturating_duration_since(now) / 4);
        let mut unsettled: BTreeSet<_> = self.work.ownership.jobs().copied().collect();
        if let VerifySlot::Running(id, ..) = self.work.verifying {
            unsettled.remove(&id); // A verify only reads.
        }
        unsettled.extend(self.work.ownership.moves());
        self.sync_disk_stats();
        let SessionActor {
            inbox,
            mut network,
            mut work,
            ..
        } = self;
        drop(inbox.commands);
        work.disk_workers.clear();
        let ready = std::mem::take(&mut network.layouts);
        let (roots, layouts) = shared_layouts(ready, &inbox.state.cache, &unsettled);
        let peers = super::actor_local::shutdown_peers(&network);
        let _ = timeout_at(at.0, network.handshakes.shutdown()).await;
        drop(network.tcp);
        let Some(dns) = work.dns.take() else {
            return CloseReport {
                timed_out: true,
                ..CloseReport::default()
            };
        };
        let io = ShutdownIo {
            disk: work.disk,
            dns,
            dht: network.discovery.dht.take(),
            portmap: network.discovery.portmap.take(),
            tasks: network.tasks,
            peers,
            roots,
            unsettled,
            layouts,
            may_write_config: at.1,
        };
        let mut sockets = network.sockets;
        let report = close_session_with_dns(
            inbox.state,
            &inbox.config,
            &inbox.seams,
            lock,
            io,
            limits,
            async move |active, dns| stopped.run(active, dns, network.udp).await,
        )
        .await;
        let _ = timeout_at(at.0, sockets.shutdown()).await;
        report
    }

    pub(super) fn retry_completion_moves(&mut self) {
        const MAX_MOVE_RETRIES: u8 = 120;
        if self.work.closing || self.work.retry_moves.is_empty() {
            return;
        }
        let ids: Vec<TorrentId> = self.work.retry_moves.keys().copied().collect();
        let now = self.inbox.seams.clock.now_unix();
        for id in ids {
            let Some((run_hook, attempts)) = self.work.retry_moves.get(&id).copied() else {
                continue;
            };
            let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
                self.work.retry_moves.remove(&id);
                continue;
            };
            if entry.flags.local_error.is_some() || completeness(entry) == Completeness::Leech {
                self.work.retry_moves.remove(&id);
                continue;
            }
            if self.work.ownership.moving(&id)
                || self.work.pending_pieces.contains_key(&id)
                || self.inbox.state.cache.has_torrent_blocks(id.0)
                || matches!(entry.torrent.state, TorrentState::Relocating(_))
            {
                continue;
            }
            let Some((_, dl)) = entry
                .resume
                .incomplete_dir
                .as_deref()
                .zip(entry.resume.download_dir.as_deref())
                .filter(|(i, d)| !i.is_empty() && !d.is_empty() && !paths_equal(i, d))
            else {
                self.work.retry_moves.remove(&id);
                self.recheck_after_commit(id, Completeness::Leech, run_hook, None);
                continue;
            };
            let (hash, dest) = (entry.torrent.info_hash, PathBuf::from(dl));
            if self.finish_completion_move(id, hash, None, dest, run_hook) {
                self.work.retry_moves.remove(&id);
                if let Some(e) = self.inbox.state.torrents.torrents.get_mut(&id)
                    && e.resume.done_date.is_none()
                {
                    e.resume.done_date = Some(now);
                    e.flags.mark_dirty(&mut e.torrent);
                    if e.resume.downloaded.unwrap_or(0) != 0 {
                        let ev = crate::discovery::announcer::AnnounceEvent::Completed;
                        self.network.discovery.announcer.queue_event(hash, ev, now);
                    }
                }
            } else if let Some(slot) = self.work.retry_moves.get_mut(&id) {
                slot.1 = attempts.saturating_add(1);
                if slot.1 >= MAX_MOVE_RETRIES {
                    self.work.retry_moves.remove(&id);
                    self.record_move_fault(hash, "completion move retry limit exceeded");
                }
            }
        }
    }
}
