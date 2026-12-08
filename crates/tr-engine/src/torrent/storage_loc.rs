//! Confined file lookup and editable torrent paths.

use super::Torrent;
use super::state::{TorrentEntry, is_done};
use crate::disk::{ConfinedDir, FileOpenOptions, cache::is_pad_path};
use crate::error::{EngineError, TorrentError, TorrentError::InvalidArgument};
use crate::seams::PrivacyProfile;
use nix::fcntl::OFlag;
use nix::sys::stat::SFlag;
use std::ffi::{OsStr, OsString};
use std::io::{self, ErrorKind};
use std::path::{Component, Path, PathBuf};
use tr_codec::metainfo::is_subpath_sanitized;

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
pub fn find_file(root: &ConfinedDir, path: &Path, p: PrivacyProfile) -> Outcome<Option<PathBuf>> {
    if is_pad_path(path) {
        return Ok(None);
    }
    let opts = FileOpenOptions::new(OFlag::O_RDONLY, 0);
    for candidate in [path.to_path_buf(), with_part_suffix(path)] {
        if optional(root.open_file(&candidate, opts, p))?.is_some() {
            return Ok(Some(candidate));
        }
    }
    Ok(None)
}
pub fn probe_dirs_for(entry: &TorrentEntry, done: bool) -> [Option<&str>; 2] {
    let r = &entry.resume;
    let dl = r.download_dir.as_deref().filter(|p| !p.is_empty());
    let inc = r.incomplete_dir.as_deref().filter(|p| !p.is_empty());
    if done { [dl, inc] } else { [inc, dl] }
}
pub fn probe_dirs(entry: &TorrentEntry) -> [Option<&str>; 2] {
    probe_dirs_for(entry, is_done(entry))
}
/// Searches active storage directories in state-aware order (`dl` first when done, else `inc`).
pub fn find_torrent_file(
    entry: &TorrentEntry,
    index: usize,
    profile: PrivacyProfile,
) -> Outcome<Option<(PathBuf, PathBuf)>> {
    find_torrent_file_in(entry, probe_dirs(entry), index, profile)
}
pub fn find_torrent_file_in(
    entry: &TorrentEntry,
    dirs: [Option<&str>; 2],
    index: usize,
    profile: PrivacyProfile,
) -> Outcome<Option<(PathBuf, PathBuf)>> {
    let Some(file) = file_subpath(entry, index).filter(|_| !is_pad_file(&entry.torrent, index))
    else {
        return Ok(None);
    };
    for base in dirs.into_iter().flatten() {
        if let Some(root) = optional(ConfinedDir::open_root(base, profile))?
            && let Some(path) = find_file(&root, Path::new(file), profile)?
        {
            return Ok(Some((base.into(), path)));
        }
    }
    Ok(None)
}
pub fn refresh_current_dir(entry: &TorrentEntry, p: PrivacyProfile) -> Outcome<Option<PathBuf>> {
    let dirs @ [first, second] = probe_dirs(entry);
    if first.is_some() && second.is_some() {
        // Sparse torrents may lack file 0; any existing file identifies the live directory.
        for index in 0..file_count(entry) {
            if let Some((base, _)) = find_torrent_file_in(entry, dirs, index, p)? {
                return Ok(Some(base));
            }
        }
    }
    Ok(first.or(second).map(PathBuf::from))
}
pub fn file_subpath(entry: &TorrentEntry, index: usize) -> Option<&str> {
    let file = entry.torrent.metainfo.as_ref()?.files.get(index)?;
    let custom = entry.resume.filenames.get(index).filter(|p| !p.is_empty());
    Some(custom.map_or(&file.path, String::as_str))
}
pub fn is_pad_file(t: &Torrent, i: usize) -> bool {
    let files = t.metainfo.as_ref().map(|m| m.files.as_slice());
    files.and_then(|f| f.get(i)).is_some_and(|f| f.is_pad)
}
pub fn file_wanted(entry: &TorrentEntry, index: usize) -> bool {
    !entry.resume.dnd.get(index).copied().unwrap_or(false)
}
pub(super) fn parent_dir(r: &ConfinedDir, path: &Path, p: PrivacyProfile) -> Outcome<ConfinedDir> {
    let mut dir = r.try_clone()?;
    for part in path.parent().ok_or_else(|| bad_path(path))?.components() {
        let Component::Normal(name) = part else {
            return Err(bad_path(path));
        };
        dir = dir.open_subdir(name, p)?;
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
        let (old_p, count) = (Path::new(old), file_count(entry));
        validate_relative(old, true)?;
        validate_relative(new_name, false)?;
        let new_p = old_p.with_file_name(new_name);
        let sub = |i| file_subpath(entry, i).map(str::to_owned);
        let mut names: Vec<_> = (0..count).filter_map(sub).collect();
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
                let p = match sfx.as_os_str().is_empty() {
                    true => new_p.clone(),
                    false => new_p.join(sfx),
                };
                *name = p.to_str().ok_or_else(|| bad_path(&p))?.to_owned();
            }
        }
        entry.resume.filenames = names;
        if affected == count && !old.contains('/') {
            entry.resume.name = Some(new_name.into());
        }
        Ok(true)
    })();
    match &result {
        Ok(_) => entry.mark_edited(now),
        Err(_) => entry.torrent.mark_changed(now),
    }
    result
}

fn rename_entry(dir: &ConfinedDir, old: &OsStr, new: &str, profile: PrivacyProfile) -> Outcome<()> {
    let (follow, leaf, new_p) = (!profile.is_strict(), Path::new(old), Path::new(new));
    let pairs = [
        (leaf.to_path_buf(), new_p.to_path_buf()),
        (with_part_suffix(leaf), with_part_suffix(new_p)),
    ];
    let mut moves = Vec::new();
    // Probe both completed and .part target names before touching disk or resume state.
    for (source, target) in pairs {
        if optional(dir.stat_entry(&target, follow))?.is_some() {
            let msg = format!("rename target '{new}' already exists");
            return Err(EngineError::Io(io::Error::new(ErrorKind::AlreadyExists, msg)).into());
        }
        if let Some(stat) = optional(dir.stat_entry(&source, follow))? {
            let kind = SFlag::from_bits_truncate(stat.st_mode);
            let bad = kind != SFlag::S_IFDIR && (kind != SFlag::S_IFREG || stat.st_nlink > 1);
            if profile.is_strict() && bad {
                return Err(EngineError::PathEscape(source).into());
            }
            moves.push((source, target));
        }
    }
    for (i, (source, target)) in moves.iter().enumerate() {
        if let Err(err) = dir.rename_within(source, target) {
            for (s, t) in moves.get(..i).into_iter().flatten().rev() {
                let _ = dir.rename_within(t, s);
            }
            return Err(err.into());
        }
    }
    Ok(())
}
fn validate_relative(text: &str, allow_slash: bool) -> Outcome<()> {
    let seg = |s: &str| !s.is_empty() && !s.contains('\0') && is_subpath_sanitized(s, true);
    let ok = (allow_slash || !text.contains('/')) && text.split('/').all(seg);
    ok.then_some(()).ok_or_else(|| bad_path(Path::new(text)))
}
fn bad_path(path: &Path) -> TorrentError {
    InvalidArgument(format!("invalid torrent path '{}'", path.display()))
}
fn file_count(entry: &TorrentEntry) -> usize {
    entry.torrent.metainfo.as_ref().map_or(0, |m| m.files.len())
}
pub fn set_files_wanted(entry: &mut TorrentEntry, files: &[usize], wanted: bool) -> Outcome<bool> {
    update_file_resume(entry, files, !wanted, false, |e| &mut e.resume.dnd)
}
pub fn set_file_priorities(entry: &mut TorrentEntry, files: &[usize], prio: i8) -> Outcome<bool> {
    if !(-1..=1).contains(&prio) {
        return Err(InvalidArgument(format!("invalid file priority {prio}")));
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
        return Err(InvalidArgument(format!("invalid file index {i}")));
    }
    let (vec, mut changed) = (select(entry), false);
    vec.resize(count, default);
    for &file in files {
        if let Some(slot) = vec.get_mut(file)
            && *slot != val
        {
            (*slot, changed) = (val, true);
        }
    }
    if changed {
        entry.flags.mark_dirty(&mut entry.torrent);
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::torrent::TorrentId;
    use crate::torrent::torrent_core_tests::{TempDir, TestResult, meta};
    use std::fs;
    const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;

    #[test]
    fn refresh_finds_sparse_torrent_without_index_zero() -> TestResult {
        let tmp = TempDir::new("sparse-move")?;
        fs::write(tmp.0.join("b.bin"), b"data")?;
        let inc = Some(tmp.0.to_string_lossy().into_owned());
        let m = meta(4, "n", 16_384, &[("a.bin", b"1"), ("b.bin", b"2")]);
        let t = Torrent::from_metainfo(TorrentId(1), m)?;
        let e = TorrentEntry::new(t, "/no".into(), inc, 0);
        assert_eq!(refresh_current_dir(&e, COMPAT)?, Some(tmp.0.clone()));
        Ok(())
    }
    #[test]
    fn rename_rejects_part_collision_and_moves_coexisting_part() -> TestResult {
        let tmp = TempDir::new("p1-39-part")?;
        let (dir, dl) = (tmp.dir()?, tmp.0.to_string_lossy().into_owned());
        for f in ["a", "a.part", "b.part", "c.part", "d", "e.part"] {
            fs::write(tmp.0.join(f), f.as_bytes())?;
        }
        let m = meta(5, "a", 16_384, &[("a", b"a"), ("c", b"c"), ("m", b"m")]);
        let mut e = TorrentEntry::new(Torrent::from_metainfo(TorrentId(1), m)?, dl, None, 1);
        for (old, new, dst) in [("a", "b", "b.part"), ("c", "d", "d"), ("m", "e", "e.part")] {
            let err = rename_path(&mut e, &dir, old, new, COMPAT, 2);
            let ok = matches!(err, Err(TorrentError::Storage(EngineError::Io(ref x))) if x.kind() == ErrorKind::AlreadyExists);
            let kept = fs::read(tmp.0.join(dst))? == dst.as_bytes();
            assert!(ok && e.resume.filenames.is_empty() && kept);
        }
        assert!(rename_path(&mut e, &dir, "a", "f", COMPAT, 3)?);
        assert!(!tmp.0.join("a").exists() && !tmp.0.join("a.part").exists());
        assert!(fs::read(tmp.0.join("f"))? == b"a" && fs::read(tmp.0.join("f.part"))? == b"a.part");
        Ok(())
    }
}
