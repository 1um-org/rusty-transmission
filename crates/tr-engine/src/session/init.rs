//! Confined startup state and persisted torrent restoration.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::io::{self, Read};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use nix::{dir::Dir, fcntl::OFlag, sys::stat::Mode};
use tr_codec::json::{Value, state_files::parse_settings};
use tr_codec::{CodecError, InfoHash, gzip::MAX_BLOCKLIST_BODY, metainfo::MagnetMetainfo};

use crate::bandwidth::{AltSpeeds, BandwidthTree, Direction};
use crate::discovery::blocklist::{Blocklist, BlocklistBuilder, MAX_BLOCKLIST_RANGES};
use crate::disk::cache::{BlockCache, BlockPool};
use crate::disk::{ConfinedDir, FileOpenOptions, lock::write_state_atomic, open_files::OpenFiles};
use crate::error::EngineError;
use crate::net::http_fetch::{CookieEntry, parse_cookies_txt};
use crate::seams::{EngineSeams, PrivacyProfile};
use crate::session::{EngineConfig, settings};
use crate::stats::SessionStats;
use crate::torrent::lifecycle::TorrentLifecycle;
use crate::torrent::queue::{QUEUE_FILENAME, TorrentQueue};

#[path = "init_layout.rs"]
mod init_layout;
#[path = "init_torrents.rs"]
pub(super) mod init_torrents;
pub(in crate::session) use init_layout::{
    ReadyLayout, open_layout_checked, open_or_create_root, resolve_layout,
};

const MAX_STATE_FILE: usize = 32 * 1024 * 1024;

pub struct ConfigDirs {
    pub config: ConfinedDir,
    pub torrents: ConfinedDir,
    pub resume: ConfinedDir,
    pub blocklists: ConfinedDir,
}

impl ConfigDirs {
    fn open(cfg: &EngineConfig) -> Result<(Self, bool), EngineError> {
        let profile = cfg.profile;
        let config = ConfinedDir::open_root(&cfg.config_dir, profile)?;
        let bytes = match read_optional(&config, "settings.json", profile, MAX_STATE_FILE) {
            Err(EngineError::Codec(CodecError::TooLarge { .. })) => {
                return Err(EngineError::ConfigCorrupt);
            }
            result => result?,
        };
        let settings_dirty = if let Some(bytes) = bytes.filter(|bytes| !bytes.is_empty()) {
            let mut prior =
                Value::Object(parse_settings(&bytes).map_err(|_| EngineError::ConfigCorrupt)?);
            settings::normalize(&mut prior)?;
            prior != cfg.raw_settings
        } else {
            true
        };
        let dirs = Self {
            torrents: config.create_subdir_all("torrents", profile)?,
            resume: config.create_subdir_all("resume", profile)?,
            blocklists: config.create_subdir_all("blocklists", profile)?,
            config,
        };
        Ok((dirs, settings_dirty))
    }
}

pub struct StartupState {
    pub dirs: ConfigDirs,
    pub torrents: TorrentLifecycle,
    pub magnets: BTreeMap<InfoHash, MagnetMetainfo>,
    pub bandwidth: BandwidthTree,
    pub alt_speeds: AltSpeeds,
    pub blocklist: Blocklist,
    pub cookies: Vec<CookieEntry>,
    pub stats: SessionStats,
    /// Torrents whose resume file was unreadable at boot; never overwritten with a blank one.
    pub preserve_resume: BTreeSet<InfoHash>,
    pub unreadable_resume: BTreeSet<InfoHash>,
    /// Newly added `.torrent`/`.magnet` filenames awaiting async `sync_all` + `sync_dir`.
    pub pending_sync_torrents: BTreeSet<String>,
    pub backup_bandwidth_groups: bool,
    pub settings_dirty: bool,
    pub cache: BlockCache,
    pub blocks: BlockPool,
    pub open_files: OpenFiles,
    queue_order: BTreeMap<String, usize>,
    move_destinations: BTreeMap<InfoHash, PathBuf>,
    move_failures: BTreeMap<InfoHash, String>,
}

impl StartupState {
    pub fn load(cfg: &EngineConfig, seams: &EngineSeams) -> Result<Self, EngineError> {
        let (dirs, settings_dirty) = ConfigDirs::open(cfg)?;
        for dir in [&dirs.config, &dirs.resume, &dirs.torrents, &dirs.blocklists] {
            if let Err(err) = crate::disk::lock::sweep_stale_temps(dir) {
                log::warn!("Skipping stale temp sweep: {err}");
            }
        }
        let read = |name| read_optional(&dirs.config, name, cfg.profile, MAX_STATE_FILE);
        let queue_order: BTreeMap<String, usize> = read(QUEUE_FILENAME)?
            .as_deref()
            .map_or_else(Vec::new, TorrentQueue::from_json_bytes)
            .into_iter()
            .enumerate()
            .map(|(index, name)| (name, index))
            .rev()
            .collect();
        let (js, benc) = (read("stats.json")?, read("stats.benc")?);
        let stats = match SessionStats::load(js.as_deref(), benc.as_deref(), &seams.clock) {
            Ok(stats) => stats,
            Err(error) => {
                log::warn!("Ignoring invalid session stats: {error}");
                SessionStats::load(None, None, &seams.clock)?
            }
        };
        let (move_destinations, move_failures) = init_torrents::recover_moves(&dirs.config, cfg)?;
        let cookies = if cfg.profile.is_strict() {
            Vec::new()
        } else {
            read("cookies.txt")?.map_or_else(Vec::new, |bytes| {
                parse_cookies_txt(&String::from_utf8_lossy(&bytes))
            })
        };
        let mut bandwidth = BandwidthTree::default();
        let backup_bandwidth_groups = match read("bandwidth-groups.json") {
            Ok(Some(groups)) => bandwidth.decode_groups_checked(&groups).map_or_else(
                |error| {
                    log::warn!("Ignoring invalid bandwidth groups: {error}");
                    true
                },
                |count| count != 0,
            ),
            Ok(None) => false,
            Err(EngineError::Codec(CodecError::TooLarge { max })) => {
                log::warn!("Ignoring oversized bandwidth-groups.json (cap {max} bytes)");
                true
            }
            Err(error) => return Err(error),
        };
        let mut alt_speeds = AltSpeeds::from_env(&seams.env);
        alt_speeds.load(settings::alt_settings(&cfg.raw_settings), &seams.clock);
        let ordinary = settings::speed_limits(&cfg.raw_settings);
        bandwidth.session.download = alt_speeds.active_limit(Direction::Download, ordinary);
        bandwidth.session.upload = alt_speeds.active_limit(Direction::Upload, ordinary);
        let bl_en = settings::flag(&cfg.raw_settings, "blocklist_enabled", false);
        let blocklist = load_blocklist_with(&dirs.blocklists, cfg, bl_en, MAX_BLOCKLIST_RANGES)?;
        let cache_size = settings::number(&cfg.raw_settings, "cache_size_mib", 4).min(64) as usize;
        Ok(Self {
            dirs,
            torrents: TorrentLifecycle::new(settings::queue_config(&cfg.raw_settings)),
            magnets: BTreeMap::new(),
            bandwidth,
            alt_speeds,
            blocklist,
            cookies,
            stats,
            preserve_resume: BTreeSet::new(),
            unreadable_resume: BTreeSet::new(),
            pending_sync_torrents: BTreeSet::new(),
            backup_bandwidth_groups,
            settings_dirty,
            cache: BlockCache::new(cache_size * 1024 * 1024),
            blocks: BlockPool::new(),
            open_files: OpenFiles::new(),
            queue_order,
            move_destinations,
            move_failures,
        })
    }
}

pub(crate) fn save_bandwidth_groups(
    config: &ConfinedDir,
    bytes: &[u8],
    backup_needed: &mut bool,
) -> Result<(), EngineError> {
    if *backup_needed {
        match config.rename_within("bandwidth-groups.json", "bandwidth-groups.json.bak") {
            Ok(()) => {}
            Err(EngineError::Io(err)) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err),
        }
        *backup_needed = false;
    }
    write_state_atomic(config, "bandwidth-groups.json", bytes, false)
}

pub(super) fn load_blocklist(
    dir: &ConfinedDir,
    cfg: &EngineConfig,
) -> Result<Blocklist, EngineError> {
    load_blocklist_with(dir, cfg, true, MAX_BLOCKLIST_RANGES)
}

#[cfg(test)]
pub(in crate::session) fn load_blocklist_capped(
    dir: &ConfinedDir,
    cfg: &EngineConfig,
    fail_on_oversize: bool,
    max_ranges: usize,
) -> Result<Blocklist, EngineError> {
    load_blocklist_with(dir, cfg, fail_on_oversize, max_ranges)
}

fn load_blocklist_with(
    dir: &ConfinedDir,
    cfg: &EngineConfig,
    fail_on_oversize: bool,
    max_ranges: usize,
) -> Result<Blocklist, EngineError> {
    use CodecError::TooLarge;
    let enabled = settings::flag(&cfg.raw_settings, "blocklist_enabled", false);
    let skip = |max| {
        log::warn!("Skipping oversized blocklists while disabled (cap {max} ranges)");
        Ok(Blocklist::new(false))
    };
    let mut builder = BlocklistBuilder::new(max_ranges);
    for path in names(dir)? {
        if path.extension().and_then(OsStr::to_str) == Some("tmp") {
            continue;
        }
        let bytes = match read_optional(dir, &path, cfg.profile, MAX_BLOCKLIST_BODY) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => continue,
            Err(err @ EngineError::Codec(TooLarge { .. })) if fail_on_oversize => return Err(err),
            Err(EngineError::Codec(TooLarge { max })) => {
                log::warn!("Skipping oversized blocklist {path:?} (cap {max} bytes)");
                continue;
            }
            Err(error) => {
                log::warn!("Skipping unreadable blocklist {path:?}: {error}");
                continue;
            }
        };
        // One file at a time: its bytes are dropped before the next is read.
        match builder.push_bytes(&bytes) {
            Ok(()) => {}
            Err(err @ EngineError::Codec(TooLarge { .. })) if fail_on_oversize => return Err(err),
            Err(EngineError::Codec(TooLarge { max })) => return skip(max),
            Err(error) => log::warn!("Skipping invalid blocklist {path:?}: {error}"),
        }
    }
    match builder.finish(enabled) {
        Err(EngineError::Codec(TooLarge { max })) if !fail_on_oversize => skip(max),
        result => result,
    }
}

fn names(dir: &ConfinedDir) -> Result<Vec<PathBuf>, EngineError> {
    let flags = OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_CLOEXEC;
    let mut entries = Dir::openat(dir, ".", flags, Mode::empty()).map_err(io::Error::from)?;
    let mut files = Vec::new();
    for entry in entries.iter() {
        let entry = entry.map_err(io::Error::from)?;
        let name = entry.file_name().to_bytes();
        if name != b"." && name != b".." {
            files.push(PathBuf::from(OsStr::from_bytes(name)));
        }
    }
    files.sort_unstable();
    Ok(files)
}

pub fn read_optional(
    dir: &ConfinedDir,
    path: impl AsRef<Path>,
    profile: PrivacyProfile,
    cap: usize,
) -> Result<Option<Vec<u8>>, EngineError> {
    read_optional_path(dir, path.as_ref(), profile, cap)
}

fn read_optional_path(
    dir: &ConfinedDir,
    path: &Path,
    profile: PrivacyProfile,
    cap: usize,
) -> Result<Option<Vec<u8>>, EngineError> {
    let opts = FileOpenOptions::new(OFlag::O_RDONLY, 0);
    let (file, _) = match dir.open_file(path, opts, profile) {
        Ok(file) => file,
        Err(EngineError::Io(error)) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    if file
        .metadata()
        .is_ok_and(|m| m.is_file() && m.len() > cap as u64)
    {
        return Err(CodecError::TooLarge { max: cap }.into());
    }
    let (mut bytes, limit) = (Vec::new(), (cap as u64).saturating_add(1));
    file.take(limit).read_to_end(&mut bytes)?;
    if bytes.len() > cap {
        return Err(CodecError::TooLarge { max: cap }.into());
    }
    Ok(Some(bytes))
}
