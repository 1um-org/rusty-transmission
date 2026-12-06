//! Restore stored torrents and complete interrupted moves.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};

use tr_codec::json::Value;
use tr_codec::metainfo::MagnetMetainfo;
use tr_codec::metainfo::{parse_magnet, parse_torrent};
use tr_codec::{CodecError, InfoHash};

use crate::disk::ConfinedDir;
use crate::disk::lock::write_state_atomic;
use crate::disk::relocate::{JournalRecovery, parse_journal, recover_journal};
use crate::error::{EngineError, TorrentError};
use crate::seams::EngineSeams;
use crate::session::{EngineConfig, settings};
use crate::torrent::lifecycle::AddTorrentParams;

#[path = "init_hash.rs"]
mod init_hash;
pub(crate) use init_hash::hash_piece;
#[path = "init_resume.rs"]
mod init_resume;
mod init_stat;
use init_resume::{ResumeLoad, invalidate_stale_files, load_resume};
use init_stat::RootCache;

use crate::session::cmd_torrent::cmd_torrent_set::set_bandwidth;

use super::{MAX_STATE_FILE, StartupState, names, read_optional};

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
            p.to_str()
                .and_then(|name| self.queue_order.get(name).copied())
                .unwrap_or(usize::MAX)
        });
        let mut loaded = 0;
        let mut roots = RootCache::default();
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
        let Some(bytes) = read_optional(&self.dirs.torrents, path, cfg.profile, MAX_STATE_FILE)?
        else {
            return Ok(false);
        };
        let (mut meta, mut magnet) = if magnet {
            let text = std::str::from_utf8(&bytes).map_err(io::Error::other)?;
            (None, Some(parse_magnet(text.trim())?))
        } else {
            let parsed = parse_torrent(&bytes)?;
            if parsed.has_v1_metadata() {
                (Some(parsed), None)
            } else {
                // No v1 pieces: a 0-block torrent would be useless; keep it as a magnet.
                let link = MagnetMetainfo {
                    info_hash: parsed.info_hash,
                    info_hash_v2: parsed.info_hash_v2,
                    name: parsed.name,
                    announce_list: parsed.announce_list,
                    webseeds: parsed.webseeds,
                };
                (None, Some(link))
            }
        };
        if let Some(m) = meta.as_mut() {
            settings::merge_default_trackers(&cfg.raw_settings, &mut m.announce_list, m.is_private);
        } else if let Some(m) = magnet.as_mut() {
            settings::merge_default_trackers(&cfg.raw_settings, &mut m.announce_list, false);
        }
        let hash = meta
            .as_ref()
            .and_then(|m| m.info_hash)
            .or_else(|| magnet.as_ref().and_then(|m| m.info_hash))
            .ok_or_else(|| CodecError::Invalid("stored torrent has no v1 info hash".into()))?;
        if self.torrents.id_by_hash(&hash).is_some() {
            return Ok(false);
        }
        if magnet.is_none() {
            let canonical = format!("{}.torrent", hash.to_hex());
            if path != Path::new(&canonical)
                && read_optional(&self.dirs.torrents, &canonical, cfg.profile, MAX_STATE_FILE)?
                    .is_none()
            {
                write_state_atomic(&self.dirs.torrents, &canonical, &bytes, false)?;
            }
        }
        let name = meta
            .as_ref()
            .map(|m| m.name.as_str())
            .or_else(|| magnet.as_ref().map(|m| m.name.as_str()));
        let loaded = load_resume(&self.dirs.resume, cfg, hash, meta.as_ref(), name);
        let (resume, preserve) = match loaded {
            ResumeLoad::Found(data) => (Some(data), false),
            ResumeLoad::Missing => (None, false),
            ResumeLoad::Unreadable => (None, true),
        };
        let def_dir = cfg.raw_settings.get("download_dir").and_then(Value::as_str);
        let download_dir = self
            .move_destinations
            .get(&hash)
            .and_then(|p| p.to_str())
            .or(def_dir)
            .unwrap_or_default();
        let rolled_forward = self.move_destinations.contains_key(&hash);
        let incomplete_dir = cfg
            .raw_settings
            .get("incomplete_dir")
            .and_then(Value::as_str)
            .filter(|s| {
                !rolled_forward
                    && !s.is_empty()
                    && settings::flag(&cfg.raw_settings, "incomplete_dir_enabled", false)
            });
        if cfg.profile.is_strict() {
            cfg.roots.validate(Path::new(download_dir))?;
            if let Some(path) = incomplete_dir {
                cfg.roots.validate(Path::new(path))?;
            }
        }
        let has_resume = resume.is_some();
        let cold_no_resume = !has_resume && magnet.is_none();
        let now = seams.clock.now_unix();
        let ctor_paused =
            Some(paused || !settings::flag(&cfg.raw_settings, "start_added_torrents", true));
        let id = self
            .torrents
            .add_with_resume(
                AddTorrentParams {
                    info_hash: hash,
                    metainfo: meta,
                    resume_bytes: None,
                    is_new_torrent: false,
                    ctor_paused,
                    download_dir: download_dir.to_owned(),
                    incomplete_dir: incomplete_dir.map(str::to_owned),
                    now_unix: now,
                    has_local_data_override: None,
                },
                resume,
            )
            .map_err(torrent_error)?;
        let mut invalidated = false;
        if let Some(entry) = self.torrents.torrents.get_mut(&id) {
            if has_resume {
                invalidated = invalidate_stale_files(entry, cfg.profile, roots);
            }
            set_bandwidth(&mut self.bandwidth, entry, cfg);
        }
        if preserve {
            self.preserve_resume.insert(hash);
        }
        let failure = self.move_failures.get(&hash).cloned();
        if let Some(message) = &failure {
            // Unmounted or unreadable move root: keep the torrent, stopped, with the reason.
            self.torrents.stop(id, now, true).map_err(torrent_error)?;
            if let Some(entry) = self.torrents.torrents.get_mut(&id) {
                entry.flags.local_error = Some(message.clone());
            }
        } else if cold_no_resume || invalidated {
            let _ = self
                .torrents
                .request_verify(id, now)
                .map_err(torrent_error)?;
        }
        if paused && failure.is_none() {
            self.torrents.stop(id, now, true).map_err(torrent_error)?;
        }
        if let Some(entry) = self.torrents.torrents.get_mut(&id) {
            if self.move_destinations.contains_key(&hash) {
                entry.resume.download_dir = Some(download_dir.to_owned());
                entry.resume.incomplete_dir = None;
                entry.flags.mark_dirty(&mut entry.torrent);
            }
            if let Some(magnet) = magnet {
                entry.resume.name.get_or_insert_with(|| magnet.name.clone());
                self.magnets.insert(hash, magnet);
            }
        }
        Ok(true)
    }
}

type Recovered = (BTreeMap<InfoHash, PathBuf>, BTreeMap<InfoHash, String>);

/// Roll interrupted moves forward. Failures (e.g. an unmounted root) never abort boot;
/// they are returned per torrent so the torrent can be stopped with a local error.
pub(super) fn recover_moves(
    dir: &ConfinedDir,
    cfg: &EngineConfig,
) -> Result<Recovered, EngineError> {
    let mut destinations = BTreeMap::new();
    let mut failures = BTreeMap::new();
    for path in names(dir)? {
        let Some(name) = path.to_str().filter(|n| n.ends_with(".move.pending")) else {
            continue;
        };
        let Some(bytes) = read_optional(dir, name, cfg.profile, MAX_STATE_FILE)? else {
            continue;
        };
        let journal = match parse_journal(&bytes) {
            Ok(journal) if journal.file_name() == name => journal,
            _ => {
                log::warn!("Ignoring invalid move journal {name}");
                continue;
            }
        };
        let attempt = (|| -> Result<JournalRecovery, EngineError> {
            if cfg.profile.is_strict() {
                cfg.roots.validate(&journal.source_root)?;
                cfg.roots.validate(&journal.destination_root)?;
            }
            let source = ConfinedDir::open_root(&journal.source_root, cfg.profile)?;
            let destination = ConfinedDir::open_root(&journal.destination_root, cfg.profile)?;
            recover_journal(&journal, &source, &destination, dir, cfg.profile).map_err(|e| e.source)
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

fn torrent_error(error: TorrentError) -> EngineError {
    match error {
        TorrentError::Storage(error) => error,
        _ => io::Error::other(error).into(),
    }
}
