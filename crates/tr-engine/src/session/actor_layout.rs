//! Bounded layout preparation: queued, dispatched, and pumped on completion.

use super::{Completion, SessionActor, accepts_wire};
use crate::disk::{ConfinedDir, DiskJobKind, FileOpenOptions};
use crate::error::EngineError;
use crate::seams::{EngineSeams, HookInvocation, PrivacyProfile, VERSION, load_local_zone};
use crate::session::actor::actor_verify::post::verified_completeness;
use crate::session::on_io::{ReadyLayout, layout_spec_with, resolve_layout};
use crate::session::{EngineConfig, EngineEvent, on_peer::effective_peer_limit};
use crate::torrent::completion::Completeness;
use crate::torrent::state::{TorrentEntry, check_tampered_files, is_complete};
use crate::torrent::{TorrentId, TorrentState};
use nix::fcntl::OFlag;
use std::path::{Path, PathBuf};
use std::{collections::BTreeMap, ffi::OsString};
use tr_codec::{json::Value, url::Url};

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

    fn clear_layout_state(&mut self, id: TorrentId) {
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
        if layout_spec_with(entry, &self.inbox.config.raw_settings).is_err() {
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
                if !self.work.pending_move_torrents.contains(&id)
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
                self.clear_layout_state(tid(id));
                self.network.dial.want_plans.remove(&tid(id));
                self.work.dnd_synced.remove(&tid(id));
                self.work.retry_moves.remove(&tid(id));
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
            let raw = &self.inbox.config.raw_settings;
            let entry = self.inbox.state.torrents.torrents.get(&id);
            let spec = entry.and_then(|e| layout_spec_with(e, raw).ok());
            let (Some(epoch), Some(spec)) = (epoch, spec) else {
                self.network.layout_queue.remove(id);
                self.network.local.layout_pending.remove(&id);
                continue;
            };
            let submitted = self.work.disk(
                DiskJobKind::Read,
                move || resolve_layout(spec, profile),
                move |res| Completion::Layout(id, epoch, res.and_then(std::convert::identity)),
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
        res: Result<ReadyLayout, EngineError>,
    ) {
        let pending = &mut self.network.local.layout_pending;
        if pending.get(&id) == Some(&epoch) {
            pending.remove(&id);
            self.network.layout_queue.complete(id);
            let entry = self.inbox.state.torrents.torrents.get(&id);
            let active =
                entry.is_some_and(|e| !matches!(e.torrent.state, TorrentState::Relocating(_)));
            if active
                && !self.work.torrent_jobs.contains(&id)
                && let Ok(layout) = res
                && !self.check_layout_data(id, &layout)
            {
                self.network.layouts.insert(id, layout);
                self.work.layout_invalidated.remove(&id);
                self.bump_layout_gen(id);
                let (opts, now) = (self.wire_options(), self.now_utp());
                for p in self.network.book.torrent_peers(id).to_vec() {
                    self.refill_peer(p, id, opts, now);
                }
            }
        }
        self.pump_layouts();
    }

    /// Stops on total data loss, or re-verifies on start if any backed file changed on disk.
    fn check_layout_data(&mut self, id: TorrentId, layout: &ReadyLayout) -> bool {
        let now = self.inbox.seams.clock.now_unix();
        let cached = self.inbox.state.cache.has_torrent_blocks(id.0);
        let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) else {
            return false;
        };
        if entry.torrent.state != TorrentState::Running || cached {
            return false;
        }
        let check = std::mem::take(&mut entry.flags.needs_tamper_check);
        if !layout.any_found && entry.torrent.completed_blocks.count() > 0 {
            let _ = entry.stop_entry(now);
            entry.flags.local_error = Some("No data found!".into());
            self.touch_view();
            return false;
        }
        if !check {
            return false;
        }
        if !check_tampered_files(entry, &layout.stamps) {
            entry.file_stamps.clone_from(&layout.stamps);
            return false;
        }
        entry.file_stamps.clear();
        if self.inbox.state.torrents.request_verify(id, now).is_ok() {
            if let Some(e) = self.inbox.state.torrents.torrents.get_mut(&id) {
                e.flags.start_when_stable = true;
            }
            self.sync_swarm_state(id);
            let _ = self.start_verify();
            self.touch_view();
            return true;
        }
        false
    }
}

pub(super) fn prepare_done_hook(
    cfg: &EngineConfig,
    seams: &EngineSeams,
    entry: &TorrentEntry,
    dir: &Path,
) -> Option<impl FnOnce() -> Result<(), EngineError> + Send + 'static> {
    let raw = &cfg.raw_settings;
    let en = raw.get("script_torrent_done_enabled");
    if !cfg.allow_scripts
        || en != Some(&Value::Bool(true))
        || (cfg.profile.is_strict() && cfg.hook_root.is_none())
    {
        return None;
    }
    let Some(Value::String(script)) = raw.get("script_torrent_done_filename") else {
        return None;
    };
    if script.is_empty() {
        return None;
    }
    let mut trackers = String::new();
    if let Some(m) = &entry.torrent.metainfo {
        for t in m.announce_list.entries() {
            if let Ok(u) = Url::parse_tracker(&t.announce) {
                trackers.push_str(&format!("{}:{},", u.host, u.port));
            }
        }
    }
    let (t, r) = (&entry.torrent, &entry.resume);
    let ver = VERSION.split_whitespace().next().unwrap_or(VERSION);
    let mut vars: BTreeMap<OsString, OsString> = BTreeMap::new();
    vars.insert("TR_APP_VERSION".into(), ver.into());
    vars.insert(
        "TR_TORRENT_BYTES_DOWNLOADED".into(),
        r.downloaded.unwrap_or(0).to_string().into(),
    );
    vars.insert("TR_TORRENT_DIR".into(), dir.as_os_str().to_owned());
    vars.insert("TR_TORRENT_HASH".into(), t.info_hash.to_hex().into());
    vars.insert("TR_TORRENT_ID".into(), t.id.0.to_string().into());
    vars.insert("TR_TORRENT_LABELS".into(), r.labels.join(",").into());
    vars.insert(
        "TR_TORRENT_NAME".into(),
        r.name.as_deref().unwrap_or_default().into(),
    );
    vars.insert(
        "TR_TORRENT_PRIORITY".into(),
        r.bandwidth_priority.unwrap_or(0).to_string().into(),
    );
    vars.insert("TR_TORRENT_TRACKERS".into(), trackers.into());
    let (mut program, root) = (PathBuf::from(script), cfg.hook_root.clone());
    let (env, mode, clock) = (seams.env.clone(), seams.hooks.clone(), seams.clock.clone());
    Some(move || {
        if let Some(root) = root {
            let root = root.canonicalize()?;
            let prog = root.join(&program).canonicalize()?;
            if !prog.starts_with(&root) || prog == root || !prog.is_file() {
                return Err(EngineError::PathEscape(prog));
            }
            program = prog;
        }
        let time = load_local_zone(&env).format_ctime(clock.now_unix());
        vars.insert("TR_TIME_LOCALTIME".into(), time.into());
        let _ = mode.run(HookInvocation::new(program, &env, &vars))?;
        Ok(())
    })
}

/// Creates the given zero-byte files (and their parent dirs) under `root`.
pub(super) fn create_empty_files<'a>(
    root: &ConfinedDir,
    profile: PrivacyProfile,
    subs: impl Iterator<Item = &'a Path>,
) -> Result<(), EngineError> {
    let opts = FileOpenOptions::new(OFlag::O_WRONLY | OFlag::O_CREAT, 0o644);
    for sub in subs {
        if let Some(parent) = sub.parent().filter(|p| !p.as_os_str().is_empty()) {
            root.create_subdir_all(parent, profile)?;
        }
        root.open_file(sub, opts, profile)?;
    }
    Ok(())
}
