//! Shared types and confined path helpers for torrent relocation.

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::path::{Component, Path, PathBuf};

use nix::errno::Errno;
use nix::sys::stat::{FileStat, SFlag, fstat};
use nix::unistd::{UnlinkatFlags, unlinkat};
use tr_codec::InfoHash;

use super::confined_fs::{ConfinedDir, FileIdentity, io_error, optional, single_component};
use crate::error::{EngineError, TorrentError};
use crate::seams::PrivacyProfile;

#[derive(Debug, thiserror::Error)]
#[error("relocate '{src}' -> '{dst}' (errno={errno:?}): {source}")]
pub struct RelocateError {
    pub src: PathBuf,
    pub dst: PathBuf,
    pub errno: Option<i32>,
    #[source]
    pub source: EngineError,
}

impl From<RelocateError> for TorrentError {
    fn from(error: RelocateError) -> Self {
        Self::RelocateFailed(error.to_string())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelocateOutcome {
    SameParent,
    Moved { files_moved: usize, cross_fs: bool },
}

pub struct RelocateRequest<'a> {
    pub info_hash: InfoHash,
    pub source_root_path: &'a Path,
    pub destination_root_path: &'a Path,
    pub source_dir: &'a ConfinedDir,
    pub destination_dir: &'a ConfinedDir,
    pub config_dir: &'a ConfinedDir,
    pub files: &'a [PathBuf],
    pub profile: PrivacyProfile,
}

pub(super) struct MoveCtx<'a> {
    pub src_root: &'a Path,
    pub dst_root: &'a Path,
    pub src_dir: &'a ConfinedDir,
    pub dst_dir: &'a ConfinedDir,
    pub cfg_dir: &'a ConfinedDir,
    pub profile: PrivacyProfile,
}

impl<'a> MoveCtx<'a> {
    pub fn from_req(req: &'a RelocateRequest<'a>) -> Self {
        Self {
            src_root: req.source_root_path,
            dst_root: req.destination_root_path,
            src_dir: req.source_dir,
            dst_dir: req.destination_dir,
            cfg_dir: req.config_dir,
            profile: req.profile,
        }
    }

    pub fn root_err(&self, source: EngineError) -> RelocateError {
        reloc_err(self.src_root, self.dst_root, source)
    }

    pub fn err(&self, rel: &Path, source: EngineError) -> RelocateError {
        reloc_err(&self.src_root.join(rel), &self.dst_root.join(rel), source)
    }

    pub fn errno(&self, rel: &Path, errno: Errno) -> RelocateError {
        self.err(rel, io_error(errno))
    }

    pub fn same_dir(&self) -> Result<bool, RelocateError> {
        if self.src_root == self.dst_root {
            return Ok(true);
        }
        let src = fstat(self.src_dir).map_err(|e| self.root_err(io_error(e)))?;
        let dst = fstat(self.dst_dir).map_err(|e| self.root_err(io_error(e)))?;
        Ok(FileIdentity::from(&src) == FileIdentity::from(&dst))
    }

    pub fn prepare_pair<'p>(
        &self,
        rel: &'p Path,
    ) -> Result<Option<(ConfinedDir, ConfinedDir, &'p OsStr, u64)>, RelocateError> {
        let (parents, leaf) = split_rel_path(rel).map_err(|e| self.err(rel, e))?;
        let Some(src_parent) = open_parent(self.src_dir, &parents, self.profile, false)
            .map_err(|e| self.err(rel, e))?
        else {
            return Ok(None);
        };
        let Some((src_id, expected_len)) =
            stat_regular(&src_parent, leaf, rel, self.profile).map_err(|e| self.err(rel, e))?
        else {
            return Ok(None);
        };
        let dst_parent = open_parent(self.dst_dir, &parents, self.profile, true)
            .map_err(|e| self.err(rel, e))?
            .ok_or_else(|| self.errno(rel, Errno::ENOENT))?;
        if let Some(dst_stat) =
            stat_opt(&dst_parent, leaf, self.profile).map_err(|e| self.err(rel, e))?
            && FileIdentity::from(&dst_stat) == src_id
        {
            return Ok(None);
        }
        Ok(Some((src_parent, dst_parent, leaf, expected_len)))
    }
}

pub(super) fn open_parent(
    root: &ConfinedDir,
    parents: &[&OsStr],
    profile: PrivacyProfile,
    create: bool,
) -> Result<Option<ConfinedDir>, EngineError> {
    if parents.is_empty() {
        return root.try_clone().map(Some);
    }
    if create {
        let path: PathBuf = parents.iter().collect();
        return root.create_subdir_all(path, profile).map(Some);
    }
    let mut dir = root.try_clone()?;
    for seg in parents {
        match dir.open_subdir(seg, profile) {
            Ok(next) => dir = next,
            Err(err) if is_errno(&err, Errno::ENOENT) => return Ok(None),
            Err(err) => return Err(err),
        }
    }
    Ok(Some(dir))
}

pub(super) fn stat_opt(
    dir: &ConfinedDir,
    leaf: &OsStr,
    profile: PrivacyProfile,
) -> Result<Option<FileStat>, EngineError> {
    match dir.stat_entry(leaf, !profile.is_strict()) {
        Ok(stat) => Ok(Some(stat)),
        Err(err) if is_errno(&err, Errno::ENOENT) => Ok(None),
        Err(err) => Err(err),
    }
}

pub(super) fn stat_regular(
    dir: &ConfinedDir,
    leaf: &OsStr,
    rel: &Path,
    profile: PrivacyProfile,
) -> Result<Option<(FileIdentity, u64)>, EngineError> {
    let Some(stat) = stat_opt(dir, leaf, profile)? else {
        return Ok(None);
    };
    if SFlag::from_bits_truncate(stat.st_mode) != SFlag::S_IFREG
        || (profile.is_strict() && stat.st_nlink > 1)
    {
        return Err(EngineError::PathEscape(rel.to_path_buf()));
    }
    let size = u64::try_from(stat.st_size).map_err(|_| io_error(Errno::EINVAL))?;
    Ok(Some((FileIdentity::from(&stat), size)))
}

pub(super) fn prune_empty_dirs(root: &ConfinedDir, files: &[PathBuf], profile: PrivacyProfile) {
    let mut dirs = BTreeSet::new();
    for file in files {
        let mut cur = file.parent();
        while let Some(parent) = cur {
            if parent.as_os_str().is_empty() {
                break;
            }
            dirs.insert((
                std::cmp::Reverse(parent.components().count()),
                parent.to_path_buf(),
            ));
            cur = parent.parent();
        }
    }
    for (_, dir_rel) in dirs {
        if let Ok((parents, leaf)) = split_rel_path(&dir_rel)
            && let Ok(Some(parent)) = open_parent(root, &parents, profile, false)
        {
            let _ = unlinkat(&parent, leaf, UnlinkatFlags::RemoveDir);
        }
    }
}

pub(super) fn split_rel_path(rel: &Path) -> Result<(Vec<&OsStr>, &OsStr), EngineError> {
    let mut segments = Vec::new();
    for part in rel.components() {
        let Component::Normal(seg) = part else {
            return Err(EngineError::PathEscape(rel.to_path_buf()));
        };
        segments.push(single_component(Path::new(seg))?);
    }
    if rel.as_os_str().as_encoded_bytes().ends_with(b"/") {
        return Err(EngineError::PathEscape(rel.to_path_buf()));
    }
    let Some((&leaf, parents)) = segments.split_last() else {
        return Err(EngineError::PathEscape(rel.to_path_buf()));
    };
    Ok((parents.to_vec(), leaf))
}

pub(super) fn is_errno(error: &EngineError, errno: Errno) -> bool {
    matches!(error, EngineError::Io(inner) if inner.raw_os_error() == Some(errno as i32))
}

pub(super) fn reloc_err(src: &Path, dst: &Path, source: EngineError) -> RelocateError {
    let errno = match &source {
        EngineError::Io(inner) => inner.raw_os_error(),
        _ => None,
    };
    RelocateError {
        src: src.to_path_buf(),
        dst: dst.to_path_buf(),
        errno,
        source,
    }
}

/// Per-run sibling names (`<leaf>.tr-reloc.<pid>.<n>.<ext>`) that are only ever claimed
/// exclusively, so a move never removes or overwrites a file it did not create.
pub(super) fn reloc_names(leaf: &OsStr, ext: &str) -> impl Iterator<Item = OsString> {
    let (leaf, pid) = (leaf.to_owned(), std::process::id());
    (0..64u32).map(move |n| {
        let mut name = leaf.clone();
        name.push(format!(".tr-reloc.{pid}.{n}.{ext}"));
        name
    })
}

pub(super) fn lstat_opt(dir: &ConfinedDir, leaf: &OsStr) -> Result<Option<FileStat>, EngineError> {
    optional(dir.stat_entry(leaf, false))
}

/// Moves an existing non-directory at `leaf` to a fresh backup name so a rename over it
/// cannot destroy it. A directory makes that rename fail on its own, so it is left alone.
pub(super) fn stash_existing(
    dir: &ConfinedDir,
    leaf: &OsStr,
) -> Result<Option<OsString>, EngineError> {
    match lstat_opt(dir, leaf)? {
        None => return Ok(None),
        Some(st) if SFlag::from_bits_truncate(st.st_mode) == SFlag::S_IFDIR => return Ok(None),
        Some(_) => {}
    }
    for backup in reloc_names(leaf, "bak") {
        if lstat_opt(dir, &backup)?.is_none() {
            dir.rename_to(leaf, dir, &backup)?;
            return Ok(Some(backup));
        }
    }
    Err(io_error(Errno::EEXIST))
}

/// Puts a stashed file back at `leaf` (`restore`) or drops it after a successful move.
pub(super) fn settle_backup(
    dir: &ConfinedDir,
    leaf: &OsStr,
    backup: Option<&OsString>,
    restore: bool,
) -> bool {
    let Some(backup) = backup else { return true };
    let res = if restore {
        dir.rename_to(backup, dir, leaf)
    } else {
        dir.unlink(backup)
    };
    if let Err(err) = &res {
        log::warn!("Settling backup of replaced destination failed: {err}");
    }
    res.is_ok()
}
