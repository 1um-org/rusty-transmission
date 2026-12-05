//! Confined file lookup and editable torrent paths.

use std::ffi::{OsStr, OsString};
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use nix::fcntl::OFlag;
use nix::sys::stat::SFlag;
use tr_codec::metainfo::is_subpath_sanitized;

use super::state::TorrentEntry;
use crate::disk::{ConfinedDir, FileOpenOptions};
use crate::error::{EngineError, TorrentError};
use crate::seams::PrivacyProfile;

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
    let opts = FileOpenOptions::new(OFlag::O_RDONLY, 0);
    for candidate in [path.to_path_buf(), with_part_suffix(path)] {
        if optional(root.open_file(&candidate, opts, profile))?.is_some() {
            return Ok(Some(candidate));
        }
    }
    Ok(None)
}

/// Searches the download directory before the incomplete directory for this file.
pub fn find_torrent_file(
    entry: &TorrentEntry,
    index: usize,
    profile: PrivacyProfile,
) -> Outcome<Option<(PathBuf, PathBuf)>> {
    let Some(file) = file_subpath(entry, index) else {
        return Ok(None);
    };
    for base in [&entry.resume.download_dir, &entry.resume.incomplete_dir] {
        if let Some(base) = base.as_deref().filter(|p| !p.is_empty())
            && let Some(root) = optional(ConfinedDir::open_root(base, profile))?
            && let Some(path) = find_file(&root, Path::new(file), profile)?
        {
            return Ok(Some((base.into(), path)));
        }
    }
    Ok(None)
}

pub fn refresh_current_dir(
    entry: &TorrentEntry,
    profile: PrivacyProfile,
) -> Outcome<Option<PathBuf>> {
    let r = &entry.resume;
    let inc = r.incomplete_dir.as_deref().filter(|p| !p.is_empty());
    if inc.is_some() {
        // Sparse torrents may lack file 0; any existing file identifies the live directory.
        for index in 0..file_count(entry) {
            if let Some((base, _)) = find_torrent_file(entry, index, profile)? {
                return Ok(Some(base));
            }
        }
    }
    Ok(inc.or(r.download_dir.as_deref()).map(PathBuf::from))
}

pub fn file_subpath(entry: &TorrentEntry, index: usize) -> Option<&str> {
    let file = entry.torrent.metainfo.as_ref()?.files.get(index)?;
    let custom = entry.resume.filenames.get(index).filter(|p| !p.is_empty());
    Some(custom.map_or(&file.path, String::as_str))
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
    for part in path.parent().ok_or_else(|| bad_path(path))?.components() {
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
    let result = (|| {
        let old_p = Path::new(old);
        validate_relative(old, true)?;
        validate_relative(new_name, false)?;
        let new_p = old_p.with_file_name(new_name);
        let count = file_count(entry);
        let mut names: Vec<_> = (0..count)
            .filter_map(|i| file_subpath(entry, i).map(str::to_owned))
            .collect();
        let has = |p: &Path| names.iter().filter(|n| Path::new(n).starts_with(p)).count();
        let affected = has(old_p);
        if affected == 0 {
            return Err(bad_path(old_p));
        }
        if new_p == old_p {
            return Ok(false);
        }
        if has(&new_p) > 0 {
            return Err(bad_path(&new_p));
        }
        let leaf = old_p.file_name().ok_or_else(|| bad_path(old_p))?;
        match parent_dir(root, old_p, profile) {
            Ok(dir) => rename_entry(&dir, leaf, new_name, profile)?,
            Err(TorrentError::Storage(EngineError::Io(e))) if e.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        for name in &mut names {
            if let Ok(sfx) = Path::new(name).strip_prefix(old_p) {
                let mut p = new_p.clone();
                if !sfx.as_os_str().is_empty() {
                    p.push(sfx);
                }
                *name = p.to_str().ok_or_else(|| bad_path(&p))?.to_owned();
            }
        }
        entry.resume.filenames = names;
        if affected == count && !old.contains('/') {
            entry.resume.name = Some(new_name.into());
        }
        Ok(true)
    })();
    if result.is_ok() {
        entry.mark_edited(now);
    } else {
        entry.torrent.mark_changed(now);
    }
    result
}

fn rename_entry(dir: &ConfinedDir, old: &OsStr, new: &str, profile: PrivacyProfile) -> Outcome<()> {
    let follow = !profile.is_strict();
    let new_p = Path::new(new);
    // Probe both completed and .part target names before touching disk or resume state.
    for target in [new_p.to_path_buf(), with_part_suffix(new_p)] {
        if optional(dir.stat_entry(&target, follow))?.is_some() {
            let msg = format!("rename target '{new}' already exists");
            return Err(EngineError::Io(std::io::Error::new(ErrorKind::AlreadyExists, msg)).into());
        }
    }
    let leaf = Path::new(old);
    for (source, target) in [
        (leaf.to_path_buf(), new_p.to_path_buf()),
        (with_part_suffix(leaf), with_part_suffix(new_p)),
    ] {
        let Some(stat) = optional(dir.stat_entry(&source, follow))? else {
            continue;
        };
        if profile.is_strict() {
            let kind = SFlag::from_bits_truncate(stat.st_mode);
            if kind != SFlag::S_IFDIR && (kind != SFlag::S_IFREG || stat.st_nlink > 1) {
                return Err(EngineError::PathEscape(source).into());
            }
        }
        dir.rename_within(&source, &target)?;
        break;
    }
    Ok(())
}

fn validate_relative(text: &str, allow_slash: bool) -> Outcome<()> {
    let valid = (allow_slash || !text.contains('/'))
        && text
            .split('/')
            .all(|s| !s.is_empty() && !s.contains('\0') && is_subpath_sanitized(s, true));
    valid.then_some(()).ok_or_else(|| bad_path(Path::new(text)))
}

fn bad_arg(msg: String) -> TorrentError {
    TorrentError::InvalidArgument(msg)
}

fn bad_path(path: &Path) -> TorrentError {
    bad_arg(format!("invalid torrent path '{}'", path.display()))
}

fn file_count(entry: &TorrentEntry) -> usize {
    entry.torrent.metainfo.as_ref().map_or(0, |m| m.files.len())
}

pub fn set_files_wanted(entry: &mut TorrentEntry, files: &[usize], wanted: bool) -> Outcome<bool> {
    update_file_resume(entry, files, !wanted, false, |e| &mut e.resume.dnd)
}

pub fn set_file_priorities(entry: &mut TorrentEntry, files: &[usize], prio: i8) -> Outcome<bool> {
    if !(-1..=1).contains(&prio) {
        return Err(bad_arg(format!("invalid file priority {prio}")));
    }
    update_file_resume(entry, files, prio, 0, |e| &mut e.resume.file_priorities)
}

fn update_file_resume<T: Copy + PartialEq>(
    entry: &mut TorrentEntry,
    files: &[usize],
    val: T,
    default: T,
    select: impl FnOnce(&mut TorrentEntry) -> &mut Vec<T>,
) -> Outcome<bool> {
    let count = file_count(entry);
    if let Some(i) = files.iter().find(|&&i| i >= count) {
        return Err(bad_arg(format!("invalid file index {i}")));
    }
    let vec = select(entry);
    vec.resize(count, default);
    let mut changed = false;
    for &file in files {
        if let Some(slot) = vec.get_mut(file)
            && *slot != val
        {
            *slot = val;
            changed = true;
        }
    }
    if changed {
        entry.flags.mark_dirty(&mut entry.torrent);
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::torrent::torrent_core_tests::{TempDir, TestResult, meta};
    use crate::torrent::{Torrent, TorrentId};

    #[test]
    fn refresh_finds_sparse_torrent_without_index_zero() -> TestResult {
        let tmp = TempDir::new("sparse-move")?;
        fs::write(tmp.0.join("b.bin"), b"data")?;
        let m = meta(4, "n", 16_384, &[("a.bin", b"1"), ("b.bin", b"2")]);
        let inc = Some(tmp.0.to_string_lossy().into_owned());
        let t = Torrent::from_metainfo(TorrentId(1), m)?;
        let e = TorrentEntry::new(t, "/no".into(), inc, 0);
        let got = refresh_current_dir(&e, PrivacyProfile::UpstreamCompat)?;
        assert_eq!(got, Some(tmp.0.clone()));
        Ok(())
    }

    #[test]
    fn rename_rejects_part_collision_without_mutating_filenames() -> TestResult {
        let tmp = TempDir::new("p1-39-part")?;
        let dir = tmp.dir()?;
        for f in ["a", "b.part", "c.part", "d", "e.part"] {
            fs::write(tmp.0.join(f), f.as_bytes())?;
        }
        let m = meta(5, "a", 16_384, &[("a", b"a"), ("c", b"c"), ("m", b"m")]);
        let dl = tmp.0.to_string_lossy().into_owned();
        let mut e = TorrentEntry::new(Torrent::from_metainfo(TorrentId(1), m)?, dl, None, 1);
        for (old, new, dst) in [("a", "b", "b.part"), ("c", "d", "d"), ("m", "e", "e.part")] {
            let err = rename_path(&mut e, &dir, old, new, PrivacyProfile::UpstreamCompat, 2);
            let exists = matches!(
                err,
                Err(TorrentError::Storage(EngineError::Io(ref x)))
                    if x.kind() == ErrorKind::AlreadyExists
            );
            assert!(exists && e.resume.filenames.is_empty());
            assert_eq!(fs::read(tmp.0.join(dst))?, dst.as_bytes());
        }
        assert!(tmp.0.join("a").is_file() && tmp.0.join("c.part").is_file());
        Ok(())
    }
}
