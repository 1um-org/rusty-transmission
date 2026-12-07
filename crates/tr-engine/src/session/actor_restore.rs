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
                let (was_verifying, preserve_stopped) =
                    torrents.torrents.get(&id).map_or((false, false), |e| {
                        let ver = e.torrent.state == crate::torrent::TorrentState::Verifying
                            || e.flags.verify_state != crate::torrent::state::VerifyState::None;
                        let keep = e.torrent.state == crate::torrent::TorrentState::Stopped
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
                    let ann = &mut self.network.discovery.announcer;
                    ann.register(torrent.info_hash, trackers, now);
                    if torrent.state == crate::torrent::TorrentState::Running {
                        let ev = crate::discovery::announcer::AnnounceEvent::Started;
                        ann.queue_event(torrent.info_hash, ev, now);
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
    let script = raw
        .get("script_torrent_done_filename")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())?;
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
    let mut vars: BTreeMap<OsString, OsString> = [
        ("TR_APP_VERSION", OsString::from(ver)),
        (
            "TR_TORRENT_BYTES_DOWNLOADED",
            r.downloaded.unwrap_or(0).to_string().into(),
        ),
        ("TR_TORRENT_DIR", dir.as_os_str().to_owned()),
        ("TR_TORRENT_HASH", t.info_hash.to_hex().into()),
        ("TR_TORRENT_ID", t.id.0.to_string().into()),
        ("TR_TORRENT_LABELS", r.labels.join(",").into()),
        (
            "TR_TORRENT_NAME",
            r.name.as_deref().unwrap_or_default().into(),
        ),
        (
            "TR_TORRENT_PRIORITY",
            r.bandwidth_priority.unwrap_or(0).to_string().into(),
        ),
        ("TR_TORRENT_TRACKERS", trackers.into()),
    ]
    .into_iter()
    .map(|(k, v)| (OsString::from(k), v))
    .collect();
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

#[cfg(test)]
mod boot_hardening_tests {
    use std::{
        fs,
        path::{Path, PathBuf},
    };
    use tr_codec::metainfo::{MakemetaInput, makemeta, parse_torrent};
    use tr_codec::resume::{ResumeData, encode, resume_filename};
    use tr_codec::{InfoHash, Style, bitfield::Bitfield, crypto::sha1_digest};

    use crate::seams::{EngineSeams, EnvMode, PrivacyProfile, StorageRoots};
    use crate::session::{EngineConfig, init::StartupState};
    use crate::torrent::TorrentState;

    type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;
    struct Tmp(PathBuf);
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn tmp(tag: &str) -> Res<Tmp> {
        let ns = std::time::UNIX_EPOCH.elapsed()?.as_nanos();
        let p = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-boot-{tag}-{}-{ns}", std::process::id()));
        fs::create_dir_all(p.join("cfg/torrents"))?;
        fs::create_dir_all(p.join("cfg/resume"))?;
        Ok(Tmp(p))
    }
    fn mk_cfg(root: &Path, dl: &Path, extra: &str) -> Res<EngineConfig> {
        let env = EnvMode::Fixed(Default::default());
        let raw = format!(r#"{{"download_dir":{:?}{extra}}}"#, dl.to_string_lossy());
        let cfg = root.join("cfg");
        Ok(EngineConfig {
            raw_settings: tr_codec::json::parse(raw.as_bytes())?,
            config_dir: cfg.clone(),
            profile: PrivacyProfile::UpstreamCompat,
            roots: StorageRoots::new(root, None, None, &env)?.with_config_dir(&cfg)?,
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: false,
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        })
    }
    fn mk_torrent(name: &str, seed: u8) -> Res<(Vec<u8>, InfoHash)> {
        let h = [sha1_digest(&vec![seed; 32_768]); 2];
        let bytes = makemeta(&MakemetaInput {
            name,
            files: &[("a.bin", 32_768), ("b.bin", 32_768)],
            piece_size: 32_768,
            piece_hashes: &h,
            ..Default::default()
        })?;
        let hash = parse_torrent(&bytes)?.info_hash.ok_or("h")?;
        Ok((bytes, hash))
    }
    fn full_resume(dl: &Path, done_date: Option<i64>) -> Vec<u8> {
        let (mut p, mut b) = (Bitfield::new(2), Bitfield::new(4));
        p.set_has_all();
        b.set_has_all();
        let data = ResumeData {
            paused: Some(false),
            pieces: Some(p),
            blocks: Some(b),
            download_dir: Some(dl.to_string_lossy().into_owned()),
            done_date,
            ..Default::default()
        };
        encode(&data, Style::Tr5)
    }

    #[test]
    fn f09_unmounted_volume_and_rolled_forward_move() -> Res {
        let (t, seams) = (tmp("f09")?, EngineSeams::default());
        let (bytes, hash) = mk_torrent("pack", 3)?;
        let hex = hash.to_hex();
        fs::write(t.0.join(format!("cfg/torrents/{hex}.torrent")), &bytes)?;
        let res_path = t.0.join("cfg/resume").join(resume_filename(&hash));
        let (absent, stub) = (t.0.join("unmounted/dl"), t.0.join("stub_mount"));
        fs::create_dir_all(&stub)?;
        for (dir, done) in [(&absent, None), (&stub, Some(99))] {
            fs::write(&res_path, full_resume(dir, done))?;
            let cfg = mk_cfg(&t.0, dir, "")?;
            let mut st = StartupState::load(&cfg, &seams)?;
            assert_eq!(st.load_torrents(&cfg, &seams, false)?, 1);
            let id = st.torrents.id_by_hash(&hash).ok_or("id")?;
            let e = st.torrents.torrents.get(&id).ok_or("e")?;
            assert_eq!(e.torrent.checked_pieces.count(), 2);
            assert_eq!(e.torrent.completed_blocks.count(), 4);
            assert!(!e.flags.dirty_resume && st.preserve_resume.contains(&hash));
            assert_eq!(e.torrent.state, TorrentState::Stopped);
            assert_eq!(e.flags.local_error.as_deref(), Some("No data found!"));
        }
        let (old_d, new_d) = (t.0.join("old"), t.0.join("new_dest"));
        fs::create_dir_all(old_d.join("pack"))?;
        fs::create_dir_all(new_d.join("pack"))?;
        for f in ["a.bin", "b.bin"] {
            fs::write(old_d.join("pack").join(f), [3u8; 32_768])?;
            fs::write(new_d.join("pack").join(f), [3u8; 32_768])?;
        }
        fs::write(&res_path, full_resume(&old_d, Some(99)))?;
        let j = format!(
            concat!(
                r#"{{"destination_root":{:?},"files":["#,
                r#"{{"destination":"pack/a.bin","expected_len":32768,"source":"pack/a.bin"}},"#,
                r#"{{"destination":"pack/b.bin","expected_len":32768,"source":"pack/b.bin"}}],"#,
                r#""info_hash":{:?},"phase":"unlinking_source","source_root":{:?}}}"#
            ),
            new_d.to_string_lossy(),
            hex,
            old_d.to_string_lossy()
        );
        fs::write(t.0.join(format!("cfg/{hex}.move.pending")), j)?;
        let cfg3 = mk_cfg(&t.0, &old_d, "")?;
        let mut st3 = StartupState::load(&cfg3, &seams)?;
        assert_eq!(st3.load_torrents(&cfg3, &seams, false)?, 1);
        let id3 = st3.torrents.id_by_hash(&hash).ok_or("id3")?;
        let e3 = st3.torrents.torrents.get(&id3).ok_or("e3")?;
        assert_eq!(
            (
                e3.torrent.checked_pieces.count(),
                e3.torrent.completed_blocks.count()
            ),
            (2, 4)
        );
        assert_eq!(e3.torrent.state, TorrentState::Running);
        assert_eq!(
            e3.resume.download_dir.as_deref(),
            Some(new_d.to_string_lossy().as_ref())
        );
        Ok(())
    }
}
