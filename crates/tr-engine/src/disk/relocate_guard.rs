//! Guards that keep a relocation from deleting a file that is not its own leftover.

use std::collections::HashSet;
use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};

use nix::sys::stat::{FileStat, SFlag};

use super::MoveFileEntry;
use super::confined_fs::{ConfinedDir, FileIdentity, optional};
use super::relocate_fs::{MoveCtx, RelocateError, open_parent, split_rel_path};
use crate::error::EngineError;

/// The files a move starts with. A destination that is one of them must not be replaced: it would
/// be stashed as a backup, or removed as a source, and lost.
pub(super) struct SourceGuard {
    ids: Vec<Option<FileIdentity>>,
    known: HashSet<FileIdentity>,
}

impl SourceGuard {
    pub fn new(ctx: &MoveCtx<'_>, files: &[PathBuf]) -> Result<Self, RelocateError> {
        let id = |rel: &PathBuf| match stat_rel(ctx, ctx.src_dir, rel) {
            Ok(stat) => Ok(stat.map(|st| FileIdentity::from(&st))),
            Err(e) => Err(ctx.err(rel, e)),
        };
        let ids = files.iter().map(id).collect::<Result<Vec<_>, _>>()?;
        let known = ids.iter().flatten().copied().collect();
        Ok(Self { ids, known })
    }

    /// Whether file `idx` was missing at the start: one found there now was put there by the move.
    pub fn was_missing(&self, idx: usize) -> bool {
        self.ids.get(idx).is_none_or(Option::is_none)
    }

    pub fn check(
        &self,
        ctx: &MoveCtx<'_>,
        rel: &Path,
        (dst_parent, leaf): (&ConfinedDir, &OsStr),
    ) -> Result<(), RelocateError> {
        let existing = optional(dst_parent.stat_entry(leaf, false)).map_err(|e| ctx.err(rel, e))?;
        if existing.is_some_and(|st| self.known.contains(&FileIdentity::from(&st))) {
            let msg = "destination is also a source of this move";
            let error = io::Error::new(io::ErrorKind::AlreadyExists, msg);
            return Err(ctx.err(rel, error.into()));
        }
        Ok(())
    }
}

fn stat_rel(
    ctx: &MoveCtx<'_>,
    root: &ConfinedDir,
    rel: &Path,
) -> Result<Option<FileStat>, EngineError> {
    let (parents, leaf) = split_rel_path(rel)?;
    match open_parent(root, &parents, ctx.profile, false)? {
        Some(parent) => optional(parent.stat_entry(leaf, false)),
        None => Ok(None),
    }
}

/// Decides which sources recovery may remove: only files the move left behind, not one put there
/// since the journal was last written (just before the first removal), and never a moved file,
/// reached through a source folder that now links to the destination.
pub(super) struct Leftovers {
    journal: Option<FileStat>,
    moved: Option<HashSet<FileIdentity>>,
}

impl Leftovers {
    pub fn new(ctx: &MoveCtx<'_>, journal: Option<FileStat>, files: &[MoveFileEntry]) -> Self {
        let moved = files.iter().map(|entry| {
            let stat = stat_rel(ctx, ctx.dst_dir, &entry.destination).ok()??;
            Some(FileIdentity::from(&stat))
        });
        let moved = moved.collect();
        Self { journal, moved }
    }

    pub fn contains(&self, dir: &ConfinedDir, leaf: &OsStr, entry: &MoveFileEntry) -> bool {
        let stat = match optional(dir.stat_entry(leaf, false)) {
            Ok(None) => return false,
            Ok(Some(stat)) => Some(stat),
            Err(_) => None,
        };
        let known = self.journal.as_ref().zip(self.moved.as_ref());
        let leftover = stat.zip(known).is_some_and(|(st, (journal, moved))| {
            !moved.contains(&FileIdentity::from(&st))
                && SFlag::from_bits_truncate(st.st_mode) == SFlag::S_IFREG
                && u64::try_from(st.st_size) == Ok(entry.expected_len)
                && (st.st_ctime, st.st_ctime_nsec) < (journal.st_mtime, journal.st_mtime_nsec)
        });
        if !leftover {
            let source = entry.source.display();
            log::warn!("Move recovery kept '{source}': it may have changed since the move");
        }
        leftover
    }
}

#[cfg(test)]
#[path = "relocate_guard_tests.rs"]
mod tests;
