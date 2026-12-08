//! Restore stored torrents and complete interrupted moves.

use nix::fcntl::OFlag;
use std::io::{self, ErrorKind::NotFound, Read as _};
use std::{collections::BTreeMap, ffi::OsStr, path::Path, path::PathBuf};
use tr_codec::{CodecError, InfoHash, json::Value};

use crate::disk::relocate::{JournalRecovery, parse_journal, recover_journal};
use crate::disk::{ConfinedDir, FileIdentity, FileOpenOptions, lock::write_state_atomic};
use crate::error::{EngineError, TorrentError};
use crate::seams::{EngineSeams, PrivacyProfile};
use crate::session::{EngineConfig, cmd_torrent::cmd_torrent_set::set_bandwidth, settings};
use crate::torrent::lifecycle::AddTorrentParams;

#[path = "init_hash.rs"]
mod init_hash;
pub(crate) use init_hash::hash_piece;
#[path = "init_resume.rs"]
mod init_resume;
mod init_stat;
use super::{MAX_STATE_FILE, StartupState, names, read_optional};
use init_resume::{
    ResumeLoad, StaleCheck, invalidate_stale_files, load_resume, parse_stored, torrent_file_rank,
    unlink_sync,
};
use init_stat::RootCache;

impl StartupState {
    /// Called after startup flags are known. Stored queue order decides which entries start first.
    pub fn load_torrents(
        &mut self,
        cfg: &EngineConfig,
        seams: &EngineSeams,
        paused: bool,
    ) -> Result<usize, EngineError> {
        let mut files = names(&self.dirs.torrents)?;
        files.sort_by_key(|p| {
            let name = p.to_str();
            let order = name.and_then(|n| self.queue_order.get(n)).copied();
            (torrent_file_rank(name), order.unwrap_or(usize::MAX))
        });
        let (mut loaded, mut roots) = (0, RootCache::default());
        for path in files {
            let ext = path.extension().and_then(OsStr::to_str);
            if !matches!(ext, Some("torrent" | "magnet")) {
                continue;
            }
            match self.load_one(cfg, seams, paused, &path, ext == Some("magnet"), &mut roots) {
                Ok(true) => loaded += 1,
                Ok(false) => {}
                Err(_) => log::error!("Skipping invalid stored torrent '{}'", path.display()),
            }
        }
        self.queue_order.clear();
        self.move_destinations.clear();
        self.move_failures.clear();
        Ok(loaded)
    }

    fn load_one(
        &mut self,
        cfg: &EngineConfig,
        seams: &EngineSeams,
        paused: bool,
        path: &Path,
        magnet: bool,
        roots: &mut RootCache,
    ) -> Result<bool, EngineError> {
        let td = &self.dirs.torrents;
        let Some(bytes) = read_optional(td, path, cfg.profile, MAX_STATE_FILE)? else {
            return Ok(false);
        };
        let (mut meta, magnet) = parse_stored(&bytes, magnet)?;
        if let Some(m) = meta.as_mut() {
            settings::merge_default_trackers(&cfg.raw_settings, &mut m.announce_list, m.is_private);
        }
        let m_hash = meta.as_ref().and_then(|m| m.info_hash);
        let hash = m_hash
            .or_else(|| magnet.as_ref().and_then(|m| m.info_hash))
            .ok_or_else(|| CodecError::Invalid("stored torrent has no v1 info hash".into()))?;
        let canonical = format!("{}.torrent", hash.to_hex());
        let is_legacy = path != Path::new(&canonical);
        let inspect = || inspect_canonical(td, (&canonical, path), cfg.profile, hash);
        if self.torrents.id_by_hash(&hash).is_some() {
            if is_legacy && inspect() == Canonical::Valid {
                unlink_sync(td, path);
            }
            return Ok(false);
        }
        if magnet.is_none() && is_legacy {
            match inspect() {
                Canonical::Valid => unlink_sync(td, path),
                Canonical::Replace => {
                    write_state_atomic(td, &canonical, &bytes, false)?;
                    unlink_sync(td, path);
                }
                Canonical::Preserve => {}
            }
        }
        let m_name = meta.as_ref().map(|m| m.name.as_str());
        let name = m_name.or_else(|| magnet.as_ref().map(|m| m.name.as_str()));
        let loaded = load_resume(&self.dirs.resume, cfg, hash, meta.as_ref(), name);
        let (resume, preserve) = match loaded {
            ResumeLoad::Found(data) => (Some(data), false),
            ResumeLoad::Missing => (None, false),
            ResumeLoad::Unreadable => (None, true),
        };
        let (has_resume, rolled) = (resume.is_some(), self.move_destinations.contains_key(&hash));
        let raw = &cfg.raw_settings;
        let fallback_dir = raw.get("download_dir").and_then(Value::as_str);
        let moved_dir = self.move_destinations.get(&hash).and_then(|p| p.to_str());
        let download_dir = moved_dir.or(fallback_dir).unwrap_or_default();
        let inc_on = !rolled && !has_resume && settings::flag(raw, "incomplete_dir_enabled", false);
        let inc_raw = raw.get("incomplete_dir").and_then(Value::as_str);
        let incomplete_dir = inc_raw.filter(|s| inc_on && !s.is_empty());
        if cfg.profile.is_strict() {
            cfg.roots.validate(Path::new(download_dir))?;
            incomplete_dir.map_or(Ok(()), |p| cfg.roots.validate(Path::new(p)).map(|_| ()))?;
        }
        let (cold_no_resume, now) = (!has_resume && magnet.is_none(), seams.clock.now_unix());
        let ctor_paused = Some(paused || !settings::flag(raw, "start_added_torrents", true));
        let params = AddTorrentParams {
            info_hash: hash,
            metainfo: meta,
            resume_bytes: None,
            is_new_torrent: false,
            ctor_paused,
            download_dir: download_dir.to_owned(),
            incomplete_dir: incomplete_dir.map(str::to_owned),
            now_unix: now,
            has_local_data_override: None,
        };
        let res = self.torrents.add_with_resume(params, resume);
        let id = res.map_err(torrent_error)?;
        if let Some(entry) = self.torrents.torrents.get_mut(&id) {
            if rolled {
                entry.resume.download_dir = Some(download_dir.to_owned());
                entry.resume.incomplete_dir = None;
                entry.flags.mark_dirty(&mut entry.torrent);
            }
            set_bandwidth(&mut self.bandwidth, entry, cfg);
        }
        if preserve {
            self.preserve_resume.insert(hash);
            self.unreadable_resume.insert(hash);
        }
        let (failure, p) = (self.move_failures.get(&hash).cloned(), cfg.profile);
        let stale = match self.torrents.torrents.get_mut(&id) {
            Some(e) if has_resume && failure.is_none() => invalidate_stale_files(e, p, roots),
            _ => StaleCheck::Clean,
        };
        match (failure, stale) {
            (Some(msg), _) => self.stop_preserved((id, hash, now), msg)?,
            (None, StaleCheck::NoData) => {
                self.stop_preserved((id, hash, now), "No data found!".into())?;
            }
            (None, s) if cold_no_resume || s == StaleCheck::Invalidated => {
                if paused {
                    self.torrents.stop(id, now, true).map_err(torrent_error)?;
                    if let Some(e) = self.torrents.torrents.get_mut(&id) {
                        e.flags.needs_verify_on_start = true;
                    }
                } else {
                    let res = self.torrents.request_verify(id, now);
                    let _ = res.map_err(torrent_error)?;
                }
            }
            (None, StaleCheck::Clean) if paused => {
                self.torrents.stop(id, now, true).map_err(torrent_error)?;
            }
            _ => {}
        }
        if let (Some(magnet), Some(entry)) = (magnet, self.torrents.torrents.get_mut(&id)) {
            entry.resume.name.get_or_insert_with(|| magnet.name.clone());
            self.magnets.insert(hash, magnet);
        }
        Ok(true)
    }

    fn stop_preserved(
        &mut self,
        (id, hash, now): (crate::torrent::TorrentId, InfoHash, i64),
        msg: String,
    ) -> Result<(), EngineError> {
        if let Some(e) = self.torrents.torrents.get_mut(&id) {
            e.date_started = 0;
        }
        self.torrents.stop(id, now, false).map_err(torrent_error)?;
        if let Some(e) = self.torrents.torrents.get_mut(&id) {
            e.flags.local_error = Some(msg);
            e.flags.clear_dirty(&mut e.torrent);
        }
        self.preserve_resume.insert(hash);
        Ok(())
    }

    #[cfg(test)]
    pub(in crate::session) fn load_torrent_file(
        &mut self,
        cfg: &EngineConfig,
        seams: &EngineSeams,
        path: &Path,
    ) -> Result<bool, EngineError> {
        self.load_one(cfg, seams, true, path, false, &mut RootCache::default())
    }
}

type Res<T> = Result<T, EngineError>;
type Recovered = (BTreeMap<InfoHash, PathBuf>, BTreeMap<InfoHash, String>);

/// Roll interrupted moves forward; failures stop that torrent instead of aborting boot.
pub(super) fn recover_moves(dir: &ConfinedDir, cfg: &EngineConfig) -> Res<Recovered> {
    let (mut destinations, mut failures) = (BTreeMap::new(), BTreeMap::new());
    for path in names(dir)? {
        let Some(name) = path.to_str().filter(|n| n.ends_with(".move.pending")) else {
            continue;
        };
        let bytes = match read_optional(dir, name, cfg.profile, MAX_STATE_FILE) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => continue,
            Err(error) => {
                log::warn!("Move journal {name} unreadable: {error}");
                if let Some(hex) = name.strip_suffix(".move.pending")
                    && let Ok(h) = InfoHash::from_hex(hex)
                {
                    failures.insert(h, format!("move journal unavailable: {error}"));
                }
                continue;
            }
        };
        let Some(journal) = parse_journal(&bytes).ok().filter(|j| j.file_name() == name) else {
            log::warn!("Ignoring invalid move journal {name}");
            continue;
        };
        let attempt = (|| -> Result<JournalRecovery, EngineError> {
            if cfg.profile.is_strict() {
                cfg.roots.validate(&journal.source_root)?;
                cfg.roots.validate(&journal.destination_root)?;
            }
            let src = ConfinedDir::open_root(&journal.source_root, cfg.profile)?;
            let dst = ConfinedDir::open_root(&journal.destination_root, cfg.profile)?;
            recover_journal(&journal, &src, &dst, dir, cfg.profile).map_err(|e| e.source)
        })();
        match attempt {
            Ok(JournalRecovery::RolledForward { .. }) => {
                destinations.insert(journal.info_hash, journal.destination_root);
            }
            Ok(_) => {}
            Err(error) => {
                log::warn!("Move recovery for {name} failed: {error}");
                failures.insert(journal.info_hash, format!("move root unavailable: {error}"));
            }
        }
    }
    Ok((destinations, failures))
}
#[derive(Debug, PartialEq, Eq)]
pub(in crate::session) enum Canonical {
    Valid,
    Replace,
    Preserve,
}
pub(in crate::session) fn inspect_canonical(
    d: &ConfinedDir,
    (name, src): (&str, &Path),
    p: PrivacyProfile,
    hash: InfoHash,
) -> Canonical {
    let opts = FileOpenOptions::new(OFlag::O_RDONLY | OFlag::O_NOFOLLOW, 0);
    let (file, id) = match d.open_file(name, opts, PrivacyProfile::VpnStrict) {
        Ok(opened) => opened,
        Err(EngineError::Io(e)) if e.kind() == NotFound => return Canonical::Replace,
        Err(_) => return Canonical::Preserve,
    };
    let meta = match (file.metadata(), d.stat_entry(src, !p.is_strict())) {
        (Ok(m), Ok(s)) if m.file_type().is_file() && FileIdentity::from(&s) != id => m,
        _ => return Canonical::Preserve,
    };
    if meta.len() > MAX_STATE_FILE as u64 {
        return Canonical::Replace;
    }
    let (mut raw, cap) = (Vec::new(), (MAX_STATE_FILE as u64).saturating_add(1));
    match file.take(cap).read_to_end(&mut raw) {
        Err(_) => return Canonical::Preserve,
        Ok(_) if raw.len() > MAX_STATE_FILE => return Canonical::Replace,
        Ok(_) => {}
    }
    match parse_stored(&raw, false) {
        Ok((Some(m), _)) if m.info_hash == Some(hash) => Canonical::Valid,
        Ok((None, Some(m))) if m.info_hash == Some(hash) => Canonical::Replace,
        Ok(_) => Canonical::Preserve,
        Err(_) => Canonical::Replace,
    }
}
fn torrent_error(error: TorrentError) -> EngineError {
    match error {
        TorrentError::Storage(error) => error,
        _ => io::Error::other(error).into(),
    }
}
