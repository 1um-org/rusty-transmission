//! Activate torrents restored at boot.

use std::io;

use crate::discovery::announcer::AnnounceEvent;
use crate::error::EngineError;
use crate::session::actor::SessionActor;
use crate::session::cmd_torrent::cmd_torrent_set::set_bandwidth;
use crate::torrent::{TorrentState, state::VerifyState};

impl SessionActor {
    pub(in crate::session) fn activate_restored(
        &mut self,
        paused: bool,
    ) -> Result<usize, EngineError> {
        let ids = std::mem::take(&mut self.inbox.restored);
        let now = self.inbox.seams.clock.now_unix();
        for &id in &ids {
            if paused {
                let torrents = &mut self.inbox.state.torrents;
                let (was_verifying, preserve_stopped) =
                    torrents.torrents.get(&id).map_or((false, false), |e| {
                        let ver = e.torrent.state == TorrentState::Verifying
                            || e.flags.verify_state != VerifyState::None;
                        let keep = e.torrent.state == TorrentState::Stopped
                            && e.flags.local_error.is_some();
                        (ver, keep)
                    });
                if !preserve_stopped {
                    torrents.stop(id, now, true).map_err(io::Error::other)?;
                }
                if was_verifying && let Some(entry) = torrents.torrents.get_mut(&id) {
                    entry.flags.needs_verify_on_start = true;
                }
            }
            let state = &mut self.inbox.state;
            if let Some(entry) = state.torrents.torrents.get(&id) {
                set_bandwidth(&mut state.bandwidth, entry, &self.inbox.config);
                let torrent = &entry.torrent;
                let meta = torrent.metainfo.as_ref();
                let mag = state.magnets.get(&torrent.info_hash);
                let announce_list = meta
                    .map(|m| &m.announce_list)
                    .or_else(|| mag.map(|m| &m.announce_list));
                if let Some(trackers) = announce_list {
                    let ann = &mut self.network.discovery.announcer;
                    ann.register(torrent.info_hash, trackers, now);
                    if torrent.state == TorrentState::Running {
                        ann.queue_event(torrent.info_hash, AnnounceEvent::Started, now);
                    }
                }
                if let Some(m) = meta
                    && !m.webseeds.is_empty()
                {
                    self.network.active_webseeds.insert(torrent.id);
                }
                self.network
                    .mse_index
                    .insert_for(torrent.id.0, torrent.info_hash);
            }
            self.prepare_layout(id);
        }
        let torrents = &self.inbox.state.torrents.torrents;
        if torrents.values().any(|e| e.flags.dirty_resume) {
            self.network.timers.save_soon(tokio::time::Instant::now());
        }
        if !ids.is_empty() {
            self.touch_view();
        }
        Ok(ids.len())
    }
}

pub(in crate::session::actor) fn prepare_done_hook(
    cfg: &crate::session::EngineConfig,
    seams: &crate::seams::EngineSeams,
    entry: &crate::torrent::state::TorrentEntry,
    dir: &std::path::Path,
) -> Option<impl FnOnce() -> crate::seams::HookOutcome + Send + 'static> {
    use crate::seams::{HookInvocation, load_local_zone};
    use std::path::PathBuf;
    use tr_codec::json::Value;
    let raw = &cfg.raw_settings;
    let en = raw.get("script_torrent_done_enabled");
    if !cfg.allow_scripts
        || en != Some(&Value::Bool(true))
        || (cfg.profile.is_strict() && cfg.hook_root.is_none())
    {
        return None;
    }
    let script = raw
        .get("script_torrent_done_filename")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())?;
    let mut vars = crate::session::scripts::torrent_env(entry, dir);
    let (program, root) = (PathBuf::from(script), cfg.hook_root.clone());
    let (env, mode, clock) = (seams.env.clone(), seams.hooks.clone(), seams.clock.clone());
    Some(move || {
        // Failures before spawn (path escape, bad root) keep the default `ran: false` outcome.
        let resolved = root.map_or(Ok(program.clone()), |root| {
            let root = root.canonicalize()?;
            let prog = root.join(&program).canonicalize()?;
            let ok = prog.starts_with(&root) && prog != root && prog.is_file();
            ok.then_some(prog.clone())
                .ok_or(EngineError::PathEscape(prog))
        });
        let program = match resolved {
            Ok(p) => p,
            Err(error) => {
                log::warn!("done hook not run: {error}");
                return Default::default();
            }
        };
        let time = load_local_zone(&env).format_ctime(clock.now_unix());
        vars.insert("TR_TIME_LOCALTIME".into(), time.into());
        let (res, out) = mode.run_outcome(HookInvocation::new(program, &env, &vars));
        if let Err(error) = res {
            log::warn!("done hook failed: {error}");
        }
        out
    })
}

#[cfg(test)]
#[path = "actor_restore_tests.rs"]
mod boot_hardening_tests;
