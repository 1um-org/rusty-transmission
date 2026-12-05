//! Bounded layout preparation: queued, dispatched, and pumped on completion.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use tr_codec::InfoHash;
use tr_codec::json::Value;

use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::seams::{EngineSeams, HookInvocation, VERSION, load_local_zone};
use crate::session::EngineConfig;
use crate::session::on_io::{ReadyLayout, layout_spec_with, resolve_layout};
use crate::session::on_peer::effective_peer_limit;
use crate::torrent::completion::{Completeness, completeness};
use crate::torrent::state::{TorrentEntry, is_complete};
use crate::torrent::{TorrentId, TorrentState};

use super::{Completion, SessionActor, accepts_wire};

impl SessionActor {
    pub(super) fn sync_swarm_state(&mut self, id: TorrentId) {
        let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
            return;
        };
        let active = self.accepts_handshake(entry);
        if !active && self.network.manager.swarm(id).is_none() {
            return;
        }
        self.network.manager.register_torrent(id, Some(effective_peer_limit(entry, &self.inbox.config.raw_settings)));
        self.network.manager.set_torrent_state(id, active, is_complete(&entry.torrent));
    }

    pub(super) fn sync_closed_layout_gens(&mut self) {
        while let Some(id) = self.work.layout_invalidated.pop_first() {
            self.network.layout_gen.remove(&id);
        }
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
    pub(super) fn apply_event_effects(&mut self, event: &crate::session::EngineEvent) {
        use crate::session::EngineEvent;
        let tid = |id: u32| crate::torrent::TorrentId(u64::from(id));
        match *event {
            EngineEvent::TorrentAdded(id) => {
                if let Some(entry) = self.inbox.state.torrents.torrents.get(&tid(id)) {
                    self.network.mse_index.insert_for(entry.torrent.id.0, entry.torrent.info_hash);
                }
                self.prepare_layout(tid(id));
            }
            EngineEvent::TorrentChanged(id) => {
                self.prepare_layout(tid(id));
                self.sync_peer_dnd(tid(id));
                let stale = self.inbox.state.torrents.torrents.get(&tid(id)).is_some_and(|e| {
                    e.resume.done_date.is_none() && completeness(e) != Completeness::Leech
                });
                if stale {
                    self.recheck_after_commit(tid(id), Completeness::Leech, true, None);
                }
            }
            EngineEvent::TorrentRemoved(id) => {
                self.network.layouts.remove(&tid(id));
                self.network.layout_gen.remove(&tid(id));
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
            let torrents = &self.inbox.state.torrents.torrents;
            let raw = &self.inbox.config.raw_settings;
            let spec = torrents.get(&id).and_then(|e| layout_spec_with(e, raw).ok());
            let (Some(epoch), Some(spec)) = (epoch, spec) else {
                self.network.layout_queue.remove(id);
                self.network.local.layout_pending.remove(&id);
                continue;
            };
            let submitted = self.work.disk(
                DiskJobKind::Read,
                move || resolve_layout(spec, profile),
                move |result| Completion::Layout(id, epoch, result.and_then(std::convert::identity)),
            );
            if submitted.is_err() {
                // Pool is busy: keep it queued and retry on the next pump.
                self.network.layout_queue.complete(id);
                self.network.layout_queue.enqueue(id);
                break;
            }
        }
    }

    pub(super) fn finish_layout(&mut self, id: TorrentId, epoch: u64, result: Result<ReadyLayout, EngineError>) {
        let pending = &mut self.network.local.layout_pending;
        if pending.get(&id) == Some(&epoch) {
            pending.remove(&id);
            self.network.layout_queue.complete(id);
            let active = self.inbox.state.torrents.torrents.get(&id)
                .is_some_and(|e| !matches!(e.torrent.state, TorrentState::Relocating(_)));
            if active && !self.work.torrent_jobs.contains(&id) && let Ok(layout) = result {
                if self.check_layout_data(id, &layout) {
                    self.pump_layouts();
                    return;
                }
                self.network.layouts.insert(id, layout);
                self.work.layout_invalidated.remove(&id);
                self.network.layout_epoch = self.network.layout_epoch.wrapping_add(1).max(1);
                self.network.layout_gen.insert(id, self.network.layout_epoch);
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
        let check = std::mem::take(&mut entry.flags.needs_tamper_check);
        if entry.torrent.state != TorrentState::Running || cached {
            return false;
        }
        if !layout.any_found && entry.torrent.completed_blocks.count() > 0 {
            let _ = entry.stop_entry(now);
            entry.flags.local_error = Some("No data found!".into());
            self.touch_view();
            return false;
        }
        if !check {
            return false;
        }
        if !crate::torrent::state::check_tampered_files(entry, &layout.stamps) {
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

    pub(super) fn finish_completion_move(&mut self, id: TorrentId, hash: InfoHash, dest: PathBuf, run_hook: bool) {
        let hook = run_hook
            .then(|| self.inbox.state.torrents.torrents.get(&id))
            .flatten()
            .and_then(|e| prepare_done_hook(&self.inbox.config, &self.inbox.seams, e, &dest));
        let Some(hook) = hook else {
            return self.start_completion_move(hash, dest);
        };
        let mut args = Value::Object(Default::default());
        if let Value::Object(map) = &mut args {
            map.insert("ids".into(), Value::Array(vec![Value::String(hash.to_hex())]));
            map.insert("location".into(), Value::String(dest.to_string_lossy().into_owned()));
            map.insert("move".into(), Value::Bool(true));
        }
        let (reply, rx) = tokio::sync::oneshot::channel();
        self.set_location(args, reply);
        let dns = self.network.dns.clone();
        let _ = self.work.spawn(async move {
            if matches!(rx.await, Ok(Ok(_)))
                && let Ok(done) = crate::spawner::submit_dns(&dns, hook)
            {
                let _ = done.await;
            }
            let (tx, _) = tokio::sync::oneshot::channel();
            Completion::Space(tx, Ok(Value::Null))
        });
    }
}

fn prepare_done_hook(
    cfg: &EngineConfig,
    seams: &EngineSeams,
    entry: &TorrentEntry,
    dir: &Path,
) -> Option<impl FnOnce() -> Result<(), EngineError> + Send + 'static> {
    let raw = &cfg.raw_settings;
    if !cfg.allow_scripts
        || raw.get("script_torrent_done_enabled").and_then(Value::as_bool) != Some(true)
        || (cfg.profile.is_strict() && cfg.hook_root.is_none())
    {
        return None;
    }
    let script = raw.get("script_torrent_done_filename").and_then(Value::as_str).filter(|s| !s.is_empty())?;
    let trackers = entry.torrent.metainfo.as_ref().map_or_else(String::new, |m| {
        m.announce_list.entries().iter()
            .filter_map(|t| tr_codec::url::Url::parse_tracker(&t.announce).ok())
            .map(|u| format!("{}:{},", u.host, u.port))
            .collect()
    });
    let ver = VERSION.split_whitespace().next().unwrap_or(VERSION);
    let mut vars: std::collections::BTreeMap<OsString, OsString> = [
        ("TR_APP_VERSION", OsString::from(ver)),
        ("TR_TORRENT_BYTES_DOWNLOADED", entry.resume.downloaded.unwrap_or(0).to_string().into()),
        ("TR_TORRENT_DIR", dir.as_os_str().to_owned()),
        ("TR_TORRENT_HASH", entry.torrent.info_hash.to_hex().into()),
        ("TR_TORRENT_ID", entry.torrent.id.0.to_string().into()),
        ("TR_TORRENT_LABELS", entry.resume.labels.join(",").into()),
        ("TR_TORRENT_NAME", entry.resume.name.as_deref().unwrap_or_default().into()),
        ("TR_TORRENT_PRIORITY", entry.resume.bandwidth_priority.unwrap_or(0).to_string().into()),
        ("TR_TORRENT_TRACKERS", trackers.into()),
    ]
    .into_iter().map(|(k, v)| (OsString::from(k), v)).collect();
    let (script, root, env, mode, clock) = (
        PathBuf::from(script), cfg.hook_root.clone(), seams.env.clone(), seams.hooks.clone(), seams.clock.clone(),
    );
    Some(move || {
        let program = match root {
            Some(root) => {
                let root = root.canonicalize()?;
                let program = root.join(&script).canonicalize()?;
                if !program.starts_with(&root) || program == root || !program.is_file() {
                    return Err(EngineError::PathEscape(program));
                }
                program
            }
            None => script,
        };
        let time = load_local_zone(&env).format_ctime(clock.now_unix());
        vars.insert(OsString::from("TR_TIME_LOCALTIME"), OsString::from(time));
        let _ = mode.run(HookInvocation::new(program, &env, &vars))?;
        Ok(())
    })
}

/// Creates the given zero-byte files (and their parent dirs) under `root`.
pub(super) fn create_empty_files<'a>(
    root: &crate::disk::ConfinedDir,
    profile: crate::seams::PrivacyProfile,
    subs: impl Iterator<Item = &'a std::path::Path>,
) -> Result<(), EngineError> {
    let flags = nix::fcntl::OFlag::O_WRONLY | nix::fcntl::OFlag::O_CREAT;
    let opts = crate::disk::FileOpenOptions::new(flags, 0o644);
    for sub in subs {
        if let Some(parent) = sub.parent().filter(|p| !p.as_os_str().is_empty()) {
            root.create_subdir_all(parent, profile)?;
        }
        root.open_file(sub, opts, profile)?;
    }
    Ok(())
}
