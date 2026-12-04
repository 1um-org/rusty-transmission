//! Confined file lookup, relocation, and editable torrent paths.

use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use nix::fcntl::OFlag;
use tr_codec::metainfo::is_subpath_sanitized;

use super::state::TorrentEntry;
use crate::disk::{ConfinedDir, FileOpenOptions};
use crate::error::{EngineError, TorrentError};
use crate::seams::PrivacyProfile;

#[path = "storage_move.rs"]
mod storage_move;

pub use storage_move::{
    LocationIo, LocationRequest, find_torrent_file, refresh_current_dir, set_location,
};

pub const PART_SUFFIX: &str = ".part";
type Outcome<T> = Result<T, TorrentError>;

pub fn with_part_suffix(path: &Path) -> PathBuf {
    let mut value = OsString::from(path);
    value.push(PART_SUFFIX);
    value.into()
}

fn optional<T>(result: Result<T, EngineError>) -> Outcome<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(EngineError::Io(error)) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub fn find_file(
    root: &ConfinedDir,
    path: &Path,
    profile: PrivacyProfile,
) -> Outcome<Option<PathBuf>> {
    Ok(find_file_and_length(root, path, profile)?.map(|(path, _)| path))
}

fn find_file_and_length(
    root: &ConfinedDir,
    path: &Path,
    profile: PrivacyProfile,
) -> Outcome<Option<(PathBuf, u64)>> {
    let opts = FileOpenOptions::new(OFlag::O_RDONLY, 0);
    for candidate in [path.to_path_buf(), with_part_suffix(path)] {
        if let Some((file, _)) = optional(root.open_file(&candidate, opts, profile))? {
            let length = file.metadata().map_err(EngineError::from)?.len();
            return Ok(Some((candidate, length)));
        }
    }
    Ok(None)
}

pub fn file_subpath(entry: &TorrentEntry, index: usize) -> Option<&str> {
    let file = entry.torrent.metainfo.as_ref()?.files.get(index)?;
    Some(
        entry
            .resume
            .filenames
            .get(index)
            .filter(|path| !path.is_empty())
            .map_or(&file.path, String::as_str),
    )
}

pub fn file_wanted(entry: &TorrentEntry, index: usize) -> bool {
    !entry.resume.dnd.get(index).copied().unwrap_or(false)
}

pub(super) fn parent_dir(
    root: &ConfinedDir,
    path: &Path,
    profile: PrivacyProfile,
) -> Outcome<ConfinedDir> {
    let mut dir = root.try_clone()?;
    let parents = path.parent().ok_or_else(|| bad_path(path))?;
    for part in parents.components() {
        let Component::Normal(name) = part else {
            return Err(bad_path(path));
        };
        dir = dir.open_subdir(name, profile)?;
    }
    Ok(dir)
}

pub fn rename_path(
    entry: &mut TorrentEntry,
    root: &ConfinedDir,
    old: &str,
    new_name: &str,
    profile: PrivacyProfile,
    now: i64,
) -> Outcome<bool> {
    let result = rename_paths(entry, root, old, new_name, profile);
    if result.is_ok() {
        entry.mark_edited(now);
    } else {
        entry.torrent.mark_changed(now);
    }
    result
}

fn rename_paths(
    entry: &mut TorrentEntry,
    root: &ConfinedDir,
    old: &str,
    new_name: &str,
    profile: PrivacyProfile,
) -> Outcome<bool> {
    let old_path = Path::new(old);
    validate_relative(old)?;
    validate_relative(new_name)?;
    if new_name.contains('/') {
        return Err(bad_path(Path::new(new_name)));
    }
    let new_path = old_path.with_file_name(new_name);
    let count = file_count(entry);
    let mut names: Vec<_> = (0..count)
        .filter_map(|index| file_subpath(entry, index).map(str::to_owned))
        .collect();
    let affected = names
        .iter()
        .filter(|name| Path::new(name).starts_with(old_path))
        .count();
    if affected == 0 {
        return Err(bad_path(old_path));
    }
    if new_path == old_path {
        return Ok(false);
    }
    if names
        .iter()
        .any(|name| Path::new(name).starts_with(&new_path))
    {
        return Err(bad_path(&new_path));
    }

    let source_leaf = old_path.file_name().ok_or_else(|| bad_path(old_path))?;
    let parent = match parent_dir(root, old_path, profile) {
        Ok(dir) => Some(dir),
        Err(TorrentError::Storage(EngineError::Io(error)))
            if error.kind() == ErrorKind::NotFound =>
        {
            None
        }
        Err(error) => return Err(error),
    };
    if let Some(dir) = parent {
        rename_entry(&dir, source_leaf, new_name, profile)?;
    }
    for name in &mut names {
        if let Ok(suffix) = Path::new(name).strip_prefix(old_path) {
            let path = if suffix.as_os_str().is_empty() {
                new_path.clone()
            } else {
                new_path.join(suffix)
            };
            *name = path.to_str().ok_or_else(|| bad_path(&path))?.to_owned();
        }
    }
    entry.resume.filenames = names;
    if affected == count && !old.contains('/') {
        entry.resume.name = Some(new_name.into());
    }
    Ok(true)
}

fn rename_entry(
    dir: &ConfinedDir,
    old: &std::ffi::OsStr,
    new: &str,
    profile: PrivacyProfile,
) -> Outcome<()> {
    let leaf = Path::new(old);
    for (source, target) in [
        (leaf.to_path_buf(), PathBuf::from(new)),
        (with_part_suffix(leaf), with_part_suffix(Path::new(new))),
    ] {
        let Some(stat) = optional(dir.stat_entry(&source, !profile.is_strict()))? else {
            continue;
        };
        if profile.is_strict() {
            use nix::sys::stat::SFlag;
            let kind = SFlag::from_bits_truncate(stat.st_mode);
            if kind != SFlag::S_IFDIR && (kind != SFlag::S_IFREG || stat.st_nlink > 1) {
                return Err(EngineError::PathEscape(source).into());
            }
        }
        if optional(dir.stat_entry(&target, !profile.is_strict()))?.is_some() {
            let message = format!("rename target '{new}' already exists");
            return Err(
                EngineError::Io(std::io::Error::new(ErrorKind::AlreadyExists, message)).into(),
            );
        }
        dir.rename_within(&source, &target)?;
        break;
    }
    Ok(())
}

fn validate_relative(text: &str) -> Outcome<()> {
    if text.split('/').any(|segment| {
        segment.is_empty() || segment.contains('\0') || !is_subpath_sanitized(segment, true)
    }) {
        return Err(bad_path(Path::new(text)));
    }
    Ok(())
}

fn bad_path(path: &Path) -> TorrentError {
    TorrentError::InvalidArgument(format!("invalid torrent path '{}'", path.display()))
}

fn file_count(entry: &TorrentEntry) -> usize {
    entry
        .torrent
        .metainfo
        .as_ref()
        .map_or(0, |meta| meta.files.len())
}

pub fn set_files_wanted(entry: &mut TorrentEntry, files: &[usize], wanted: bool) -> Outcome<bool> {
    let count = check_indices(entry, files)?;
    entry.resume.dnd.resize(count, false);
    let mut changed = false;
    for &file in files {
        if let Some(dnd) = entry.resume.dnd.get_mut(file)
            && *dnd == wanted
        {
            *dnd = !wanted;
            changed = true;
        }
    }
    if changed {
        entry.flags.mark_dirty(&mut entry.torrent);
    }
    Ok(changed)
}

pub fn set_file_priorities(
    entry: &mut TorrentEntry,
    files: &[usize],
    priority: i8,
) -> Outcome<bool> {
    if !(-1..=1).contains(&priority) {
        return Err(TorrentError::InvalidArgument(format!(
            "invalid file priority {priority}"
        )));
    }
    let count = check_indices(entry, files)?;
    entry.resume.file_priorities.resize(count, 0);
    let mut changed = false;
    for &file in files {
        if let Some(current) = entry.resume.file_priorities.get_mut(file)
            && *current != priority
        {
            *current = priority;
            changed = true;
        }
    }
    if changed {
        entry.flags.mark_dirty(&mut entry.torrent);
    }
    Ok(changed)
}

fn check_indices(entry: &TorrentEntry, files: &[usize]) -> Outcome<usize> {
    let count = file_count(entry);
    if let Some(index) = files.iter().find(|&&index| index >= count) {
        return Err(TorrentError::InvalidArgument(format!(
            "invalid file index {index}"
        )));
    }
    Ok(count)
}
