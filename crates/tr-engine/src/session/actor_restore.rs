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
    use std::fs;
    use std::path::{Path, PathBuf};
    use tr_codec::metainfo::{MakemetaInput, makemeta, parse_torrent};
    use tr_codec::resume::{ResumeData, encode, resume_filename};
    use tr_codec::{InfoHash, Style, bitfield::Bitfield, crypto::sha1_digest};

    use crate::seams::{EngineSeams, EnvMode, PrivacyProfile, StorageRoots};
    use crate::session::{EngineConfig, init::StartupState};
    use crate::torrent::TorrentState;

    type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;
    type LegCtx = (Tmp, EngineConfig, PathBuf, String, PathBuf);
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
    fn mk_torrent(name: &str, seed: u8, tracker: Option<&str>) -> Res<(Vec<u8>, InfoHash)> {
        let h = [sha1_digest(&vec![seed; 32_768]); 2];
        let al = tracker.map(|u| tr_codec::metainfo::AnnounceList::from_tiers(&[vec![u.into()]]));
        let bytes = makemeta(&MakemetaInput {
            name,
            files: &[("a.bin", 32_768), ("b.bin", 32_768)],
            piece_size: 32_768,
            piece_hashes: &h,
            announce_list: al.as_ref(),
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
    fn boot_one(cfg: &EngineConfig, paused: bool) -> Res<StartupState> {
        let seams = EngineSeams::default();
        let mut st = StartupState::load(cfg, &seams)?;
        assert_eq!(st.load_torrents(cfg, &seams, paused)?, 1);
        Ok(st)
    }
    fn legacy_setup(tag: &str, h: InfoHash, canon: &[u8], leg: &[u8]) -> Res<LegCtx> {
        let t = tmp(tag)?;
        let hex = h.to_hex();
        let canonical = t.0.join(format!("cfg/torrents/{hex}.torrent"));
        let legacy_name = format!("pack.{}.torrent", hex.get(..16).ok_or("hex")?);
        let legacy = t.0.join("cfg/torrents").join(&legacy_name);
        fs::write(&canonical, canon)?;
        fs::write(&legacy, leg)?;
        let cfg = mk_cfg(&t.0, &t.0.join("dl"), "")?;
        Ok((t, cfg, canonical, legacy_name, legacy))
    }

    #[test]
    fn f09_unmounted_volume_and_rolled_forward_move() -> Res {
        let t = tmp("f09")?;
        let (bytes, hash) = mk_torrent("pack", 3, None)?;
        let hex = hash.to_hex();
        fs::write(t.0.join(format!("cfg/torrents/{hex}.torrent")), &bytes)?;
        let res_path = t.0.join("cfg/resume").join(resume_filename(&hash));
        let (absent, stub) = (t.0.join("unmounted/dl"), t.0.join("stub_mount"));
        fs::create_dir_all(&stub)?;
        for (dir, done) in [(&absent, None), (&stub, Some(99)), (&stub, None)] {
            fs::write(&res_path, full_resume(dir, done))?;
            let st = boot_one(&mk_cfg(&t.0, dir, "")?, false)?;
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
        let (nd, od) = (new_d.to_string_lossy(), old_d.to_string_lossy());
        let j = format!(
            concat!(
                r#"{{"destination_root":{:?},"files":["#,
                r#"{{"destination":"pack/a.bin","expected_len":32768,"source":"pack/a.bin"}},"#,
                r#"{{"destination":"pack/b.bin","expected_len":32768,"source":"pack/b.bin"}}],"#,
                r#""info_hash":{:?},"phase":"unlinking_source","source_root":{:?}}}"#
            ),
            nd, hex, od
        );
        fs::write(t.0.join(format!("cfg/{hex}.move.pending")), j)?;
        let st3 = boot_one(&mk_cfg(&t.0, &old_d, "")?, false)?;
        let id3 = st3.torrents.id_by_hash(&hash).ok_or("id3")?;
        let e3 = st3.torrents.torrents.get(&id3).ok_or("e3")?;
        assert_eq!(e3.torrent.checked_pieces.count(), 2);
        assert_eq!(e3.torrent.completed_blocks.count(), 4);
        assert_eq!(e3.torrent.state, TorrentState::Running);
        assert_eq!(e3.resume.download_dir.as_deref(), Some(nd.as_ref()));
        Ok(())
    }
    #[test]
    fn corrupt_canonical_torrent_is_replaced_by_legacy_migration() -> Res {
        use std::os::unix::fs::PermissionsExt as _;
        let (bytes, hash) = mk_torrent("pack", 5, None)?;
        let (_t, cfg, canonical, _, legacy) =
            legacy_setup("f13", hash, b"not-a-valid-bencode-torrent", &bytes)?;
        let _ = boot_one(&cfg, true)?;
        assert!(fs::read(&canonical)? == bytes && !legacy.exists());
        let _ = boot_one(&cfg, true)?;
        // Oversized (> MAX_STATE_FILE) canonical is replaced from valid legacy and survives reboot.
        fs::File::create(&canonical)?.set_len(32 * 1024 * 1024 + 1)?;
        fs::write(&legacy, &bytes)?;
        let _ = boot_one(&cfg, true)?;
        assert!(fs::read(&canonical)? == bytes && !legacy.exists());
        let _ = boot_one(&cfg, true)?;
        // Unreadable (I/O error) canonical retains legacy without overwriting so reboot restores it.
        fs::write(&legacy, &bytes)?;
        fs::set_permissions(&canonical, fs::Permissions::from_mode(0o000))?;
        let r1 = boot_one(&cfg, true);
        let kept = legacy.exists();
        let r2 = boot_one(&cfg, true);
        fs::set_permissions(&canonical, fs::Permissions::from_mode(0o644))?;
        assert!(r1.is_ok() && kept && r2.is_ok());
        Ok(())
    }
    #[test]
    fn valid_canonical_torrent_is_not_overwritten_by_legacy() -> Res {
        let (canon_bytes, hash) = mk_torrent("pack", 7, Some("http://canonical.example/a"))?;
        let (legacy_bytes, hash2) = mk_torrent("pack", 7, Some("http://legacy.example/a"))?;
        assert!(hash == hash2 && canon_bytes != legacy_bytes);
        let (_t, cfg, canonical, legacy_name, legacy) =
            legacy_setup("canon", hash, &canon_bytes, &legacy_bytes)?;
        let seams = EngineSeams::default();
        // Direct load_one on legacy path before canonical never overwrites valid canonical.
        let mut st1 = StartupState::load(&cfg, &seams)?;
        assert!(st1.load_torrent_file(&cfg, &seams, true, Path::new(&legacy_name))?);
        assert!(fs::read(&canonical)? == canon_bytes && !legacy.exists());
        // Full load_torrents loads canonical tracker and unlinks legacy without overwriting canonical.
        fs::write(&legacy, &legacy_bytes)?;
        let st2 = boot_one(&cfg, true)?;
        let id = st2.torrents.id_by_hash(&hash).ok_or("id")?;
        let entry = st2.torrents.torrents.get(&id).ok_or("m")?;
        let meta = entry.torrent.metainfo.as_ref().ok_or("m")?;
        let first = meta.announce_list.entries().first();
        assert_eq!(
            first.map(|a| a.announce.as_str()),
            Some("http://canonical.example/a")
        );
        assert!(fs::read(&canonical)? == canon_bytes && !legacy.exists());
        Ok(())
    }
}
