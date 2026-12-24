#![forbid(unsafe_code)]

use std::io;
use std::path::{Component, Path, PathBuf};

use bytes::Bytes;
use nix::unistd::{UnlinkatFlags, unlinkat};
use tr_codec::geometry::BlockInfo;
use tr_codec::metainfo::{TorrentMetainfo, is_subpath_sanitized};
use tr_codec::resume::resume_filename;

use crate::disk::ConfinedDir;
use crate::disk::cache::{BlockStorage, TorrentDiskIo, TorrentFileLayout};
use crate::disk::open_files::{OpenFiles, OpenFilesDeltas};
use crate::disk::prealloc::Preallocation;
use crate::error::{EngineError, TorrentError};
use crate::seams::PrivacyProfile;
use crate::session::settings;
use crate::torrent::Torrent;
use crate::torrent::state::TorrentEntry;
use crate::torrent::storage_loc::{
    file_subpath, find_file, find_torrent_file_in, probe_dirs, refresh_current_dir, rename_path,
    with_part_suffix,
};

use super::{EngineConfig, command_error, invalid, validate_storage};

pub(super) type Blocks = Vec<(u32, Bytes)>;

pub(super) struct RemovalWork {
    pub(super) snapshot: TorrentEntry,
    pub(super) blocks: Blocks,
}

pub(super) struct RemovalDirs {
    pub(super) torrents: ConfinedDir,
    pub(super) resume: ConfinedDir,
}

impl RemovalWork {
    pub(super) fn run(
        &self,
        config: &EngineConfig,
        dirs: &RemovalDirs,
        delete: bool,
        deltas: &mut OpenFilesDeltas,
    ) -> Result<(), EngineError> {
        validate_entry_locations(&self.snapshot, config)?;
        if delete {
            delete_files(&self.snapshot, config)?;
        } else if !self.blocks.is_empty() {
            flush_blocks(&self.snapshot, &self.blocks, config, deltas)?;
        }
        let hash = self.snapshot.torrent.info_hash;
        let hex = hash.to_hex();
        let prefix = hex.get(..16).unwrap_or(&hex);
        unlink_if_exists(&dirs.torrents, Path::new(&format!("{hex}.torrent")))?;
        unlink_if_exists(&dirs.torrents, Path::new(&format!("{hex}.magnet")))?;
        let meta = self.snapshot.torrent.metainfo.as_ref();
        let meta_name = meta.map(|m| m.name.as_str());
        let resume_name = self
            .snapshot
            .resume
            .name
            .as_deref()
            .filter(|r| Some(*r) != meta_name);
        let mut resumes = vec![resume_filename(&hash)];
        for legacy in [meta_name, resume_name].into_iter().flatten() {
            for ext in ["torrent", "magnet"] {
                if let Some(file) = legacy_file(legacy, prefix, ext) {
                    unlink_if_exists(&dirs.torrents, Path::new(&file))?;
                }
            }
            resumes.extend(legacy_file(legacy, prefix, "resume"));
        }
        // Boot no longer finds the torrent, so a failure below must not bring it back in memory.
        let warn = |result: Result<(), EngineError>| {
            if let Err(error) = result {
                log::warn!("Torrent removed, but its state cleanup failed: {error}");
            }
        };
        for file in &resumes {
            warn(unlink_if_exists(&dirs.resume, Path::new(file)));
        }
        warn(dirs.torrents.sync_dir());
        warn(dirs.resume.sync_dir());
        Ok(())
    }
}

pub(super) fn snapshot(entry: &TorrentEntry) -> TorrentEntry {
    let t = &entry.torrent;
    let mut torrent = Torrent::from_magnet(t.id, t.info_hash);
    torrent.metainfo = t.metainfo.as_ref().map(|meta| TorrentMetainfo {
        name: meta.name.clone(),
        files: meta.files.clone(),
        ..TorrentMetainfo::default()
    });
    torrent.file_pieces.clone_from(&t.file_pieces);
    let mut snapshot = TorrentEntry::new(torrent, String::new(), None, 0);
    let prior = &entry.resume;
    snapshot.resume.download_dir.clone_from(&prior.download_dir);
    snapshot
        .resume
        .incomplete_dir
        .clone_from(&prior.incomplete_dir);
    snapshot.resume.filenames.clone_from(&prior.filenames);
    snapshot.resume.name.clone_from(&prior.name);
    snapshot
}

pub(super) fn rename_data(
    entry: &mut TorrentEntry,
    config: &EngineConfig,
    old: &str,
    new: &str,
    now: i64,
) -> Result<(), EngineError> {
    validate_entry_locations(entry, config)?;
    let profile = config.profile;
    let base = refresh_current_dir(entry, profile)
        .map_err(command_error)?
        .ok_or_else(|| invalid("missing torrent data directory"))?;
    validate_storage(config, &base)?;
    let root = ConfinedDir::open_root(&base, profile)?;
    rename_path(entry, &root, old, new, profile, now)
        .map(|_| ())
        .map_err(|error| match error {
            TorrentError::Storage(EngineError::Io(error))
                if error.raw_os_error() == Some(nix::errno::Errno::EINVAL as i32) =>
            {
                invalid("invalid torrent path")
            }
            other => command_error(other),
        })
}

fn flush_blocks(
    entry: &TorrentEntry,
    blocks: &Blocks,
    config: &EngineConfig,
    deltas: &mut OpenFilesDeltas,
) -> Result<(), EngineError> {
    let profile = config.profile;
    let base = refresh_current_dir(entry, profile)
        .map_err(command_error)?
        .ok_or_else(|| invalid("missing torrent data directory"))?;
    validate_storage(config, &base)?;
    let root = crate::session::init::open_or_create_root(&base, profile)?;
    let count = entry.torrent.metainfo.as_ref().map_or(0, |m| m.files.len());
    let partial = settings::flag(&config.raw_settings, "rename_partial_files", true);
    let paths = file_paths(entry, &root, count, partial, profile)?;
    let pieces = entry
        .torrent
        .file_pieces
        .as_ref()
        .ok_or_else(|| invalid("missing torrent file layout"))?;
    let id = entry.torrent.id.0;
    let preallocation = match settings::number(&config.raw_settings, "preallocation", 1) {
        1 => Preallocation::Sparse,
        2 => Preallocation::Full,
        _ => Preallocation::None,
    };
    let mut open_files = OpenFiles::new();
    let mut io = TorrentDiskIo {
        open_files: &mut open_files,
        resolve: |key| {
            (key == id).then_some(TorrentFileLayout {
                root: &root,
                file_pieces: pieces,
                paths: &paths,
                preallocation,
                profile,
            })
        },
    };
    let res: Result<(), EngineError> = blocks.iter().try_for_each(|(index, bytes)| {
        let at = u64::from(*index) * u64::from(BlockInfo::BLOCK_SIZE);
        io.write_torrent_bytes(id, at, bytes)
    });
    deltas.fold(open_files.take_deltas());
    res
}

fn file_paths(
    entry: &TorrentEntry,
    root: &ConfinedDir,
    count: usize,
    partial: bool,
    profile: PrivacyProfile,
) -> Result<Vec<PathBuf>, EngineError> {
    let mut paths = Vec::with_capacity(count);
    for index in 0..count {
        if crate::torrent::storage_loc::is_pad_file(&entry.torrent, index) {
            paths.push(PathBuf::new());
            continue;
        }
        let path = Path::new(
            file_subpath(entry, index).ok_or_else(|| invalid("missing torrent file path"))?,
        );
        let existing = find_file(root, path, profile).map_err(command_error)?;
        paths.push(existing.unwrap_or_else(|| {
            if partial {
                with_part_suffix(path)
            } else {
                path.to_path_buf()
            }
        }));
    }
    Ok(paths)
}

fn delete_files(entry: &TorrentEntry, config: &EngineConfig) -> Result<(), EngineError> {
    let profile = config.profile;
    let count = entry.torrent.metainfo.as_ref().map_or(0, |m| m.files.len());
    let dirs = probe_dirs(entry);
    // Open one parent directory at a time so large torrents cannot exhaust descriptors.
    for index in 0..count {
        let Some((base, path)) =
            find_torrent_file_in(entry, dirs, index, profile).map_err(command_error)?
        else {
            continue;
        };
        validate_storage(config, &base)?;
        let mut dir = ConfinedDir::open_root(&base, profile)?;
        let parent = path
            .parent()
            .ok_or_else(|| invalid("missing file parent"))?;
        for component in parent.components() {
            let Component::Normal(name) = component else {
                return Err(EngineError::PathEscape(path));
            };
            dir = dir.open_subdir(name, profile)?;
        }
        let name = path
            .file_name()
            .ok_or_else(|| invalid("missing file name"))?;
        unlink_if_exists(&dir, Path::new(name))?;
        prune_parents(config.profile, &base, parent);
    }
    Ok(())
}

/// Remove now-empty torrent subdirectories, deepest first, never the root itself.
fn prune_parents(profile: PrivacyProfile, base: &Path, parent: &Path) {
    let names: Vec<_> = parent.components().collect();
    for depth in (1..=names.len()).rev() {
        let Ok(mut dir) = ConfinedDir::open_root(base, profile) else {
            return;
        };
        for component in names.iter().take(depth.saturating_sub(1)) {
            let Component::Normal(name) = component else {
                return;
            };
            match dir.open_subdir(name, profile) {
                Ok(next) => dir = next,
                Err(_) => return,
            }
        }
        let Some(Component::Normal(leaf)) = names.get(depth.saturating_sub(1)) else {
            return;
        };
        if unlinkat(&dir, *leaf, UnlinkatFlags::RemoveDir).is_err() {
            return;
        }
    }
}

fn legacy_file(name: &str, prefix: &str, ext: &str) -> Option<String> {
    let bad = name.is_empty()
        || name.contains(['/', '\0'])
        || matches!(name, "." | "..")
        || !is_subpath_sanitized(name, true);
    if bad {
        return None;
    }
    let out = format!("{name}.{prefix}.{ext}");
    (out.len() <= 255).then_some(out)
}

fn unlink_if_exists(dir: &ConfinedDir, name: &Path) -> Result<(), EngineError> {
    match dir.unlink(name) {
        Err(EngineError::Io(error)) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

fn validate_entry_locations(
    entry: &TorrentEntry,
    config: &EngineConfig,
) -> Result<(), EngineError> {
    let dirs = [
        entry.resume.download_dir.as_deref(),
        entry.resume.incomplete_dir.as_deref(),
    ];
    for text in dirs.into_iter().flatten().filter(|t| !t.is_empty()) {
        validate_storage(config, Path::new(text))?;
    }
    Ok(())
}
