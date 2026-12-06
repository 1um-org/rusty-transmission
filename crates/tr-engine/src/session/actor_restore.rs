//! Activate torrents restored at boot.

use std::io;

use crate::error::EngineError;
use crate::session::cmd_torrent::cmd_torrent_set::set_bandwidth;

use crate::session::actor::SessionActor;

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
                torrents.stop(id, now, true).map_err(io::Error::other)?;
            }
            let state = &mut self.inbox.state;
            if let Some(entry) = state.torrents.torrents.get(&id) {
                set_bandwidth(&mut state.bandwidth, entry, &self.inbox.config);
                let torrent = &entry.torrent;
                let announce_list =
                    torrent
                        .metainfo
                        .as_ref()
                        .map(|m| &m.announce_list)
                        .or_else(|| {
                            state
                                .magnets
                                .get(&torrent.info_hash)
                                .map(|m| &m.announce_list)
                        });
                if let Some(trackers) = announce_list {
                    self.network
                        .discovery
                        .announcer
                        .register(torrent.info_hash, trackers, now);
                    if torrent.state == crate::torrent::TorrentState::Running {
                        self.network.discovery.announcer.queue_event(
                            torrent.info_hash,
                            crate::discovery::announcer::AnnounceEvent::Started,
                            now,
                        );
                    }
                }
                if let Some(meta) = &torrent.metainfo
                    && !meta.webseeds.is_empty()
                {
                    self.network.active_webseeds.insert(torrent.id);
                }
                self.network
                    .mse_index
                    .insert_for(torrent.id.0, torrent.info_hash);
            }
            self.prepare_layout(id);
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
) -> Option<impl FnOnce() -> Result<(), EngineError> + Send + 'static> {
    use crate::seams::{HookInvocation, VERSION, load_local_zone};
    use std::{collections::BTreeMap, ffi::OsString, path::PathBuf};
    use tr_codec::{json::Value, url::Url};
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
