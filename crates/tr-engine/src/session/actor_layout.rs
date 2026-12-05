//! Bounded layout preparation: queued, dispatched, and pumped on completion.

use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::session::on_io::{ReadyLayout, resolve_layout};
use crate::session::on_peer::effective_peer_limit;
use crate::torrent::TorrentId;

use super::actor_verify::layout_spec;
use super::{Completion, SessionActor};

impl SessionActor {
    pub(super) fn prepare_layout(&mut self, id: TorrentId) {
        let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
            return;
        };
        self.network.manager.register_torrent(
            id,
            Some(effective_peer_limit(entry, &self.inbox.config.raw_settings)),
        );
        self.network.manager.set_torrent_state(
            id,
            self.accepts_handshake(entry),
            crate::torrent::state::is_complete(&entry.torrent),
        );
        if layout_spec(entry).is_err() {
            return;
        }
        // A newer request supersedes any queued or in-flight preparation.
        self.network.layouts.remove(&id);
        self.network.layout_queue.remove(id);
        self.network.local.reserve_layout(id);
        self.network.layout_queue.enqueue(id);
        self.pump_layouts();
    }

    /// Layout and peer-state side effects of a torrent event, before it is published.
    pub(super) fn apply_event_effects(&mut self, event: &crate::session::EngineEvent) {
        use crate::session::EngineEvent;
        let tid = |id: u32| crate::torrent::TorrentId(u64::from(id));
        match *event {
            EngineEvent::TorrentAdded(id) => {
                if let Some(entry) = self.inbox.state.torrents.torrents.get(&tid(id)) {
                    self.network
                        .mse_index
                        .insert_for(entry.torrent.id.0, entry.torrent.info_hash);
                }
                self.prepare_layout(tid(id));
            }
            EngineEvent::TorrentChanged(id) => {
                self.prepare_layout(tid(id));
                self.sync_peer_dnd(tid(id));
                let stale = self
                    .inbox
                    .state
                    .torrents
                    .torrents
                    .get(&tid(id))
                    .is_some_and(|e| {
                        let inc = e.resume.incomplete_dir.as_deref().unwrap_or_default();
                        !inc.is_empty()
                            && Some(inc) != e.resume.download_dir.as_deref()
                            && e.resume.done_date.is_none()
                            && crate::torrent::completion::completeness(e)
                                != crate::torrent::completion::Completeness::Leech
                    });
                if stale {
                    let leech = crate::torrent::completion::Completeness::Leech;
                    self.recheck_after_commit(tid(id), leech, true, None);
                }
            }
            EngineEvent::TorrentRemoved(id) => {
                self.network.layouts.remove(&tid(id));
                self.work.dnd_synced.remove(&tid(id));
                self.network.mse_index.remove_for(u64::from(id));
                self.work.close_torrent_files(tid(id));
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
        while let Some(id) = self.network.layout_queue.pop_ready() {
            let epoch = self.network.local.layout_pending.get(&id).copied();
            let spec = self
                .inbox
                .state
                .torrents
                .torrents
                .get(&id)
                .and_then(|entry| layout_spec(entry).ok());
            let (Some(epoch), Some(spec)) = (epoch, spec) else {
                self.network.layout_queue.remove(id);
                self.network.local.layout_pending.remove(&id);
                continue;
            };
            let submitted = self.work.disk(
                DiskJobKind::Read,
                move || resolve_layout(spec, profile),
                move |result| {
                    Completion::Layout(id, epoch, result.and_then(std::convert::identity))
                },
            );
            if submitted.is_err() {
                // Pool is busy: keep it queued and retry on the next pump.
                self.network.layout_queue.complete(id);
                self.network.layout_queue.enqueue(id);
                break;
            }
        }
    }

    pub(super) fn finish_layout(
        &mut self,
        id: TorrentId,
        epoch: u64,
        result: Result<ReadyLayout, EngineError>,
    ) {
        let pending = &mut self.network.local.layout_pending;
        if pending.get(&id) == Some(&epoch) {
            pending.remove(&id);
            self.network.layout_queue.complete(id);
            let active = self
                .inbox
                .state
                .torrents
                .torrents
                .get(&id)
                .is_some_and(|e| {
                    !matches!(e.torrent.state, crate::torrent::TorrentState::Relocating(_))
                });
            if active
                && !self.work.torrent_jobs.contains(&id)
                && let Ok(layout) = result
            {
                self.fail_if_no_data(id, &layout);
                self.network.layouts.insert(id, layout);
                let (opts, now) = (self.wire_options(), self.now_utp());
                for p in self.network.book.torrent_peers(id).to_vec() {
                    self.refill_peer(p, id, opts, now);
                }
            }
        }
        self.pump_layouts();
    }

    /// A running torrent with recorded progress but no files on disk must stop, not seed zeroes.
    fn fail_if_no_data(&mut self, id: TorrentId, layout: &ReadyLayout) {
        let now = self.inbox.seams.clock.now_unix();
        let cached = self.inbox.state.cache.has_torrent_blocks(id.0);
        let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) else {
            return;
        };
        let running = entry.torrent.state == crate::torrent::TorrentState::Running;
        if running && !cached && !layout.any_found && entry.torrent.completed_blocks.count() > 0 {
            let _ = entry.stop_entry(now);
            entry.flags.local_error = Some("No data found!".into());
            self.touch_view();
        }
    }
}

/// Creates the given zero-byte files (and their parent dirs) under `root`.
pub(super) fn create_empty_files<'a>(
    root: &crate::disk::ConfinedDir,
    profile: crate::seams::PrivacyProfile,
    subs: impl Iterator<Item = &'a std::path::Path>,
) {
    let flags = nix::fcntl::OFlag::O_WRONLY | nix::fcntl::OFlag::O_CREAT;
    let opts = crate::disk::FileOpenOptions::new(flags, 0o644);
    for sub in subs {
        if let Some(parent) = sub.parent().filter(|p| !p.as_os_str().is_empty()) {
            let _ = root.create_subdir_all(parent, profile);
        }
        let _ = root.open_file(sub, opts, profile);
    }
}
