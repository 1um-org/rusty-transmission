//! Bounded layout preparation: queued, dispatched, and pumped on completion.

use super::{Completion, SessionActor, accepts_wire};
use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::session::actor::actor_verify::post::verified_completeness;
use crate::session::io_faults::IoFault;
use crate::session::layout_queue::{layout_matches_spec, unchecked_complete_pieces};
use crate::session::on_io::{ReadyLayout, layout_spec_with, resolve_layout};
use crate::session::{EngineEvent, on_peer::effective_peer_limit};
use crate::torrent::completion::Completeness;
use crate::torrent::state::{check_tampered_files, is_complete};
use crate::torrent::{TorrentId, TorrentState};

impl SessionActor {
    pub(super) fn sync_swarm_state(&mut self, id: TorrentId) {
        let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
            return;
        };
        let active = self.accepts_handshake(entry);
        if !active && self.network.manager.swarm(id).is_none() {
            return;
        }
        let lim = effective_peer_limit(entry, &self.inbox.config.raw_settings);
        let mgr = &mut self.network.manager;
        mgr.register_torrent(id, Some(lim));
        mgr.set_torrent_state(id, active, is_complete(&entry.torrent));
    }

    pub(super) fn bump_layout_gen(&mut self, id: TorrentId) -> u64 {
        self.network.layout_epoch = self.network.layout_epoch.wrapping_add(1).max(1);
        let epoch = self.network.layout_epoch;
        self.network.layout_gen.insert(id, epoch);
        epoch
    }

    pub(super) fn ensure_layout_gen(&mut self, id: TorrentId) -> Option<u64> {
        self.network.layouts.contains_key(&id).then(|| {
            let cur = self.network.layout_gen.get(&id).copied().unwrap_or(0);
            Some(cur)
                .filter(|&g| g != 0)
                .unwrap_or_else(|| self.bump_layout_gen(id))
        })
    }

    pub(super) fn clear_layout_state(&mut self, id: TorrentId) {
        self.network.layouts.remove(&id);
        self.network.layout_gen.remove(&id);
        self.work.layout_invalidated.remove(&id);
    }

    pub(super) fn prepare_layout(&mut self, id: TorrentId) {
        self.sync_swarm_state(id);
        let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
            return;
        };
        if !accepts_wire(entry) && !self.inbox.state.cache.has_torrent_blocks(id.0) {
            self.clear_layout_state(id);
            self.network.layout_queue.remove(id);
            self.network.local.layout_pending.remove(&id);
            return;
        }
        let Ok(spec) = layout_spec_with(entry, &self.inbox.config.raw_settings) else {
            return;
        };
        if !entry.flags.needs_tamper_check
            && !self.network.local.layout_pending.contains_key(&id)
            && self
                .network
                .layouts
                .get(&id)
                .is_some_and(|l| layout_matches_spec(l, &spec))
        {
            return;
        }
        // A newer request supersedes any queued or in-flight preparation.
        self.clear_layout_state(id);
        self.network.layout_queue.remove(id);
        self.network.local.reserve_layout(id);
        self.network.layout_queue.enqueue(id);
        self.pump_layouts();
    }

    /// Layout and peer-state side effects of a torrent event, before it is published.
    pub(super) fn apply_event_effects(&mut self, event: &EngineEvent) {
        let tid = |id: u32| TorrentId(u64::from(id));
        match *event {
            EngineEvent::TorrentAdded(id) => {
                if let Some(e) = self.inbox.state.torrents.torrents.get(&tid(id)) {
                    let mse = &mut self.network.mse_index;
                    mse.insert_for(e.torrent.id.0, e.torrent.info_hash);
                }
                self.prepare_layout(tid(id));
            }
            EngineEvent::TorrentChanged(id) => {
                let id = tid(id);
                self.prepare_layout(id);
                self.sync_peer_dnd(id);
                if !self.work.ownership.moving(&id)
                    && !self.work.retry_moves.contains_key(&id)
                    && !self.work.pending_pieces.contains_key(&id)
                    && !self.inbox.state.cache.has_torrent_blocks(id.0)
                    && let Some(e) = self.inbox.state.torrents.torrents.get(&id)
                    && e.resume.done_date.is_none()
                    && e.flags.local_error.is_none()
                    && !matches!(e.torrent.state, TorrentState::Relocating(_))
                    && verified_completeness(e) != Completeness::Leech
                {
                    self.recheck_after_commit(id, Completeness::Leech, true, None);
                }
            }
            EngineEvent::TorrentRemoved(id) => {
                let id_t = tid(id);
                let (torrents, local) = (&self.inbox.state.torrents, &mut self.network.local);
                if let Some(e) = torrents.torrents.get(&id_t) {
                    local.remove_lpd_due(&e.torrent.info_hash);
                    local.dht.due.remove(&e.torrent.info_hash);
                }
                local.retain_lpd_due(|h| torrents.id_by_hash(h).is_some());
                local
                    .dht
                    .due
                    .retain(|h, _| torrents.id_by_hash(h).is_some());
                self.clear_layout_state(id_t);
                self.network.dial.want_plans.remove(&id_t);
                self.work.dnd_synced.remove(&id_t);
                self.work.retry_moves.remove(&id_t);
                self.network.mse_index.remove_for(u64::from(id));
                self.work.close_torrent_files(id_t);
                self.work.piece_blame.forget_torrent(id_t);
                self.cancel_paused_verify(id_t);
            }
            EngineEvent::SessionChanged => {}
        }
    }

    /// Dispatches queued layouts while fewer than the in-flight cap are running.
    pub(super) fn pump_layouts(&mut self) {
        if self.network.layout_queue.is_empty() {
            return;
        }
        let profile = self.inbox.config.profile;
        let mut deferred = Vec::new();
        while let Some(id) = self.network.layout_queue.pop_ready() {
            if self.work.ownership.job_running(&id) {
                self.network.layout_queue.complete(id);
                deferred.push(id);
                continue;
            }
            let epoch = self.network.local.layout_pending.get(&id).copied();
            let raw = &self.inbox.config.raw_settings;
            let entry = self
                .inbox
                .state
                .torrents
                .torrents
                .get(&id)
                .filter(|e| accepts_wire(e) || self.inbox.state.cache.has_torrent_blocks(id.0));
            let spec = entry.and_then(|e| layout_spec_with(e, raw).ok());
            let (Some(epoch), Some(spec)) = (epoch, spec) else {
                self.network.layout_queue.remove(id);
                self.network.local.layout_pending.remove(&id);
                continue;
            };
            let submitted = self.work.disk(
                DiskJobKind::Layout,
                move || resolve_layout(spec, profile),
                move |res| Completion::Layout(id, epoch, res.and_then(std::convert::identity)),
            );
            if submitted.is_err() {
                // Pool is busy: keep it queued and retry on the next pump.
                self.network.layout_queue.complete(id);
                deferred.push(id);
                break;
            }
        }
        for id in deferred {
            let _ = self.network.layout_queue.enqueue(id);
        }
    }

    pub(super) fn finish_layout(
        &mut self,
        id: TorrentId,
        epoch: u64,
        res: Result<ReadyLayout, EngineError>,
    ) {
        let pending = &mut self.network.local.layout_pending;
        if pending.get(&id) == Some(&epoch) {
            pending.remove(&id);
            self.network.layout_queue.complete(id);
            let entry = self.inbox.state.torrents.torrents.get(&id);
            let active =
                entry.is_some_and(|e| !matches!(e.torrent.state, TorrentState::Relocating(_)));
            let wanted = entry.is_some_and(|e| {
                accepts_wire(e) || self.inbox.state.cache.has_torrent_blocks(id.0)
            });
            if active && wanted && self.work.ownership.job_running(&id) {
                self.network.local.reserve_layout(id);
                self.network.layout_queue.enqueue(id);
            } else if active && wanted {
                match res {
                    Ok(mut layout) if !self.check_layout_data(id, &layout) => {
                        // File stamps are only used during startup/tamper verification above.
                        layout.stamps = Vec::new();
                        self.network.layouts.insert(id, layout);
                        self.work.layout_invalidated.remove(&id);
                        self.bump_layout_gen(id);
                        if let Some(e) = self.inbox.state.torrents.torrents.get(&id) {
                            let pieces = unchecked_complete_pieces(e);
                            if !pieces.is_empty() {
                                let _ = self.stage_pieces(id, pieces);
                            }
                        }
                        let (opts, now) = (self.wire_options(), self.now_utp());
                        for p in self.network.book.torrent_peers(id).to_vec() {
                            self.refill_peer(p, id, opts, now);
                        }
                    }
                    Ok(_) => {}
                    Err(error) => {
                        let now = self.inbox.seams.clock.now_unix();
                        self.fail_torrent_io(id, IoFault::Layout, &error.to_string(), now);
                    }
                }
            }
        }
        self.pump_layouts();
    }

    /// Stops on total data loss, or re-verifies on start if any backed file changed on disk.
    fn check_layout_data(&mut self, id: TorrentId, layout: &ReadyLayout) -> bool {
        let now = self.inbox.seams.clock.now_unix();
        let (check, has_physical_blocks) = match self.inbox.state.torrents.torrents.get_mut(&id) {
            Some(entry) if entry.torrent.state == TorrentState::Running => {
                let t = &entry.torrent;
                let backed = t.completed_blocks.count() > 0
                    && layout.paths.iter().enumerate().any(|(i, p)| {
                        !crate::disk::cache::is_pad_path(p)
                            && layout
                                .file_pieces
                                .byte_span_for_file(i)
                                .filter(|s| s.begin < s.end)
                                .is_some_and(|s| {
                                    let a = t.blocks.byte_loc(s.begin).block as usize;
                                    let b = t.blocks.byte_loc(s.end - 1).block as usize;
                                    t.completed_blocks.count_range(a, b + 1) > 0
                                })
                    });
                (std::mem::take(&mut entry.flags.needs_tamper_check), backed)
            }
            _ => return false,
        };
        let has_cached = self.inbox.state.cache.has_torrent_blocks(id.0);
        if !layout.any_found && !has_cached && has_physical_blocks {
            self.stop_faulted_torrent(id, now, |entry| {
                entry.flags.local_error = Some("No data found!".into());
            });
            if let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) {
                let hash = entry.torrent.info_hash;
                entry.flags.clear_dirty(&mut entry.torrent);
                self.inbox.state.enter_preserve_resume(hash);
            }
            return true;
        }
        let st = &mut self.inbox.state;
        if (layout.any_found || has_cached)
            && let Some(h) = st.torrents.torrents.get(&id).map(|e| e.torrent.info_hash)
            && st.data_found_clears_preserve(&h)
            && let Some(entry) = st.torrents.torrents.get_mut(&id)
        {
            entry.flags.mark_dirty(&mut entry.torrent);
        }
        if !check {
            return false;
        }
        let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) else {
            return false;
        };
        if !check_tampered_files(entry, &layout.stamps) {
            entry.file_stamps.clone_from(&layout.stamps);
            return false;
        }
        entry.file_stamps.clear();
        let t = self.tel();
        t.tamper_detected = t.tamper_detected.saturating_add(1);
        if self.inbox.state.torrents.request_verify(id, now).is_ok() {
            if let Some(e) = self.inbox.state.torrents.torrents.get_mut(&id) {
                e.flags.start_when_stable = true;
            }
            self.sync_swarm_state(id);
            let _ = self.start_verify();
            return true;
        }
        false
    }
}

#[cfg(test)]
#[path = "actor_layout_tests.rs"]
mod tests;
