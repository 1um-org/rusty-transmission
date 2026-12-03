//! Confined startup state and persisted torrent restoration.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io::{self, Read};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use nix::dir::Dir;
use nix::fcntl::OFlag;
use nix::sys::stat::Mode;
use tr_codec::blocklist::{encode_v3, merge_ranges};
use tr_codec::geometry::FilePieceMap;
use tr_codec::gzip::MAX_BLOCKLIST_BODY;
use tr_codec::json::Value;
use tr_codec::json::state_files::parse_settings;
use tr_codec::metainfo::MagnetMetainfo;
use tr_codec::{CodecError, InfoHash};

use crate::bandwidth::{AltSpeeds, BandwidthTree, Direction};
use crate::discovery::blocklist::Blocklist;
use crate::disk::cache::{BlockCache, BlockPool};
use crate::disk::open_files::OpenFiles;
use crate::disk::prealloc::Preallocation;
use crate::disk::{ConfinedDir, FileOpenOptions};
use crate::error::EngineError;
use crate::net::http_fetch::{CookieEntry, parse_cookies_txt};
use crate::seams::{EngineSeams, PrivacyProfile};
use crate::session::on_io::LayoutSpec;
use crate::session::shutdown::CacheLayout;
use crate::session::{EngineConfig, settings};
use crate::stats::SessionStats;
use crate::torrent::lifecycle::TorrentLifecycle;
use crate::torrent::queue::{QUEUE_FILENAME, TorrentQueue};
use crate::torrent::storage_loc::find_file;

#[path = "init_torrents.rs"]
pub(super) mod init_torrents;

use init_torrents::recover_moves;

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
    pub dht_state: Option<Vec<u8>>,
    pub settings_dirty: bool,
    pub cache: BlockCache,
    pub blocks: BlockPool,
    pub open_files: OpenFiles,
    queue_order: Vec<String>,
    move_destinations: BTreeMap<InfoHash, PathBuf>,
}

impl StartupState {
    pub fn load(cfg: &EngineConfig, seams: &EngineSeams) -> Result<Self, EngineError> {
        let (dirs, settings_dirty) = ConfigDirs::open(cfg)?;
        let read = |name| read_optional(&dirs.config, name, cfg.profile, MAX_STATE_FILE);
        let queue_order = read(QUEUE_FILENAME)?
            .as_deref()
            .map_or_else(Vec::new, TorrentQueue::from_json_bytes);
        let stats = match SessionStats::load(
            read("stats.json")?.as_deref(),
            read("stats.benc")?.as_deref(),
            &seams.clock,
        ) {
            Ok(stats) => stats,
            Err(error) => {
                log::warn!("Ignoring invalid session stats: {error}");
                SessionStats::load(None, None, &seams.clock)?
            }
        };
        let move_destinations = recover_moves(&dirs.config, cfg)?;
        let cookies = if cfg.profile.is_strict() {
            Vec::new()
        } else {
            read("cookies.txt")?.map_or_else(Vec::new, |bytes| {
                parse_cookies_txt(&String::from_utf8_lossy(&bytes))
            })
        };
        let mut bandwidth = BandwidthTree::default();
        if let Some(groups) = read("bandwidth-groups.json")?
            && let Err(error) = bandwidth.decode_groups(&groups)
        {
            log::warn!("Ignoring invalid bandwidth groups: {error}");
        }
        let mut alt_speeds = AltSpeeds::from_env(&seams.env);
        alt_speeds.load(settings::alt_settings(&cfg.raw_settings), &seams.clock);
        let ordinary = settings::speed_limits(&cfg.raw_settings);
        bandwidth.session.download = alt_speeds.active_limit(Direction::Download, ordinary);
        bandwidth.session.upload = alt_speeds.active_limit(Direction::Upload, ordinary);
        let blocklist = load_blocklist(&dirs.blocklists, cfg)?;
        let dht_state = read_optional(&dirs.config, "dht.dat", cfg.profile, 32_768)?;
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
            dht_state,
            settings_dirty,
            cache: BlockCache::new(cache_size * 1024 * 1024),
            blocks: BlockPool::new(),
            open_files: OpenFiles::new(),
            queue_order,
            move_destinations,
        })
    }
}

pub(super) fn load_blocklist(
    dir: &ConfinedDir,
    cfg: &EngineConfig,
) -> Result<Blocklist, EngineError> {
    let enabled = settings::flag(&cfg.raw_settings, "blocklist_enabled", false);
    let mut result = Blocklist::new(enabled);
    let mut ranges = Vec::new();
    for path in names(dir)? {
        if path.extension().and_then(OsStr::to_str) == Some("tmp") {
            continue;
        }
        if let Some(bytes) = read_optional(dir, path, cfg.profile, MAX_BLOCKLIST_BODY)? {
            let mut part = Blocklist::new(enabled);
            if part.reload(&bytes).is_ok() {
                ranges.extend_from_slice(part.ranges());
            }
        }
    }
    if !ranges.is_empty() {
        merge_ranges(&mut ranges);
        result.reload(&encode_v3(&ranges))?;
    }
    Ok(result)
}

fn names(dir: &ConfinedDir) -> Result<Vec<PathBuf>, EngineError> {
    let flags = OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_CLOEXEC;
    let mut entries = Dir::openat(dir, ".", flags, Mode::empty()).map_err(errno)?;
    let mut files = Vec::new();
    for entry in entries.iter() {
        let entry = entry.map_err(errno)?;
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
    let opts = FileOpenOptions::new(OFlag::O_RDONLY, 0);
    let (file, _) = match dir.open_file(path, opts, profile) {
        Ok(file) => file,
        Err(EngineError::Io(error)) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut bytes = Vec::new();
    file.take((cap as u64).saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.len() > cap {
        return Err(CodecError::TooLarge { max: cap }.into());
    }
    Ok(Some(bytes))
}

fn errno(error: nix::errno::Errno) -> io::Error {
    io::Error::from_raw_os_error(error as i32)
}

#[derive(Clone)]
pub(in crate::session) struct ReadyLayout {
    pub(in crate::session) root_path: PathBuf,
    pub(in crate::session) file_pieces: FilePieceMap,
    pub(in crate::session) paths: Vec<PathBuf>,
    pub(in crate::session) preallocation: Preallocation,
}

pub(in crate::session) fn resolve_layout(
    spec: LayoutSpec,
    profile: PrivacyProfile,
) -> Result<ReadyLayout, EngineError> {
    let (root_path, l, _) = resolve_with_root(spec, profile)?;
    let (file_pieces, paths, preallocation) = (l.file_pieces, l.paths, l.preallocation);
    Ok(ReadyLayout {
        root_path,
        file_pieces,
        paths,
        preallocation,
    })
}

pub(in crate::session) fn open_layout(
    spec: LayoutSpec,
    profile: PrivacyProfile,
) -> Result<CacheLayout, EngineError> {
    open_layout_checked(spec, profile).map(|(layout, _)| layout)
}

pub(in crate::session) fn open_layout_checked(
    spec: LayoutSpec,
    profile: PrivacyProfile,
) -> Result<(CacheLayout, bool), EngineError> {
    resolve_with_root(spec, profile).map(|(_, layout, found)| (layout, found))
}

fn resolve_with_root(
    spec: LayoutSpec,
    profile: PrivacyProfile,
) -> Result<(PathBuf, CacheLayout, bool), EngineError> {
    let probe = |dir: &ConfinedDir, p: &PathBuf| find_file(dir, p, profile).ok().flatten();
    let dl = spec.download_dir.as_deref().and_then(|d| {
        ConfinedDir::open_root(d, profile)
            .ok()
            .map(|f| (d.to_path_buf(), f))
    });
    let (rp, root) = match dl {
        Some((dp, fd)) if spec.paths.iter().any(|p| probe(&fd, p).is_some()) => (dp, fd),
        _ => (
            spec.base.clone(),
            ConfinedDir::open_root(&spec.base, profile)?,
        ),
    };
    let mut any_found = false;
    let paths = spec
        .paths
        .into_iter()
        .map(|p| match probe(&root, &p) {
            Some(found) => {
                any_found = true;
                found
            }
            None => p,
        })
        .collect();
    let layout = CacheLayout {
        root,
        file_pieces: spec.pieces,
        paths,
        preallocation: Default::default(),
    };
    Ok((rp, layout, any_found))
}
