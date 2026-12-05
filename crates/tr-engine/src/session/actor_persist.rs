//! Send snapshots and verify chunks to the disk worker pool.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use tokio::time::{Instant, timeout_at};

use crate::disk::DiskJobKind;
use crate::disk::lock::ConfigLock;
use crate::error::EngineError;
use crate::session::listeners::masked_resume;
use crate::session::shutdown::{SharedLayout, ShutdownIo, close_session_with_dns};
use crate::session::{CloseReport, Reply, settings};
use crate::torrent::completion::{Completeness, completeness, paths_equal};
use crate::torrent::{TorrentId, TorrentState};

use super::{SessionActor, busy};

pub(super) use super::actor_work::Completion;

pub(super) struct SaveCompletion {
    returned: Option<Reply<()>>,
    result: Result<(), EngineError>,
    written: Vec<(TorrentId, u64)>,
    queue_gen: Option<u64>,
    settings: bool,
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
        let in_flight = self.in_flight();
        let (snapshot, written, queue_gen) = crate::session::listeners::prepare_snapshot(
            &mut self.inbox.state,
            &self.inbox.seams,
            &in_flight,
        )?;
        let settings_dirty = self.inbox.state.settings_dirty;
        let pending = settings_dirty
            .then(|| {
                Ok::<_, EngineError>((
                    self.inbox.config.clone(),
                    self.lock.try_clone()?,
                    self.inbox.seams.env.clone(),
                ))
            })
            .transpose()?;
        let job = move || {
            if let Some((config, lock, env)) = pending {
                settings::save(&config, &lock, &env)?;
            }
            snapshot()
        };
        let returned = returned.take();
        self.work.disk(DiskJobKind::DurableWrite, job, move |r| {
            super::Completion::Save(SaveCompletion {
                returned,
                result: r.and_then(|x| x),
                written,
                queue_gen,
                settings: settings_dirty,
            })
        })?;
        self.inbox.state.settings_dirty = false;
        Ok(())
    }

    /// Torrents with a running job or queued piece writes; their unverified blocks are unsafe.
    fn in_flight(&self) -> BTreeSet<TorrentId> {
        let jobs = self.work.torrent_jobs.iter().copied();
        jobs.chain(self.work.pending_pieces.keys().copied())
            .collect()
    }

    pub(super) fn finish_save(&mut self, finished: SaveCompletion) {
        self.work.saving = false;
        if finished.result.is_ok() {
            self.clear_written_dirty(&finished.written);
            if let Some(generation) = finished.queue_gen {
                self.inbox.state.torrents.queue.mark_saved(generation);
            }
        } else if finished.settings {
            self.inbox.state.settings_dirty = true;
        }
        if let Some(returned) = finished.returned {
            let _ = returned.send(finished.result);
        } else if let Err(error) = finished.result {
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

    pub(super) async fn settle_jobs(&mut self, deadline: Instant) {
        self.work.http_queue.clear();
        let _ = self.network.http_cancel.send(true);
        self.network.local.cancel_portmap();
        while Instant::now() < deadline {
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
                || !self.work.torrent_jobs.is_empty()
                || self.work.saving
                || self.network.local.portmap_busy();
            if !busy {
                break;
            }
            self.work.disk.pump();
            let Ok(Some(event)) = timeout_at(deadline, self.work.completed.recv()).await else {
                break;
            };
            self.work.pending = self.work.pending.saturating_sub(1);
            self.on_completion(event);
        }
        self.work.closing = true;
    }
    pub(super) async fn shutdown(mut self, lock: &ConfigLock, deadline: Instant) -> CloseReport {
        self.settle_jobs(deadline).await;
        let stopped = self.prepare_stopped();
        let SessionActor {
            inbox,
            mut network,
            mut work,
            ..
        } = self;
        drop(inbox.commands);
        work.disk_workers.clear();
        let (mut roots, mut index, mut layouts) = (Vec::new(), BTreeMap::new(), BTreeMap::new());
        for (id, r) in std::mem::take(&mut network.layouts)
            .into_iter()
            .filter(|(id, _)| inbox.state.cache.has_torrent_blocks(id.0))
        {
            let root = *index.entry(r.root_path.clone()).or_insert_with(|| {
                roots.push(r.root_path.clone());
                roots.len() - 1
            });
            let (file_pieces, paths, preallocation) = (r.file_pieces, r.paths, r.preallocation);
            layouts.insert(
                id,
                SharedLayout {
                    root,
                    file_pieces,
                    paths,
                    preallocation,
                },
            );
        }
        let peers = super::actor_local::shutdown_peers(&network);
        let _ = timeout_at(deadline, network.handshakes.shutdown()).await;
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
            unsettled_moves: std::mem::take(&mut work.pending_move_torrents),
            layouts,
            may_write_config: true,
        };
        let mut sockets = network.sockets;
        let report = close_session_with_dns(
            inbox.state,
            &inbox.config,
            &inbox.seams,
            lock,
            io,
            deadline,
            async move |active, dns| stopped.run(active, dns, network.udp).await,
        )
        .await;
        let _ = timeout_at(deadline, sockets.shutdown()).await;
        report
    }

    pub(super) fn finish_move_defer(&mut self, id: TorrentId, run_hook: bool, busy: bool) {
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
            if self.work.pending_move_torrents.contains(&id)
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
            if self.finish_completion_move(id, hash, dest, run_hook) {
                self.work.retry_moves.remove(&id);
                if let Some(e) = self.inbox.state.torrents.torrents.get_mut(&id)
                    && e.resume.done_date.is_none()
                {
                    e.resume.done_date = Some(now);
                    e.flags.mark_dirty(&mut e.torrent);
                    if e.resume.downloaded.unwrap_or(0) != 0 {
                        self.network.discovery.announcer.queue_event(
                            hash,
                            crate::discovery::announcer::AnnounceEvent::Completed,
                            now,
                        );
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
