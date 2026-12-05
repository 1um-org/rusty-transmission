#![allow(clippy::disallowed_methods)]
//! Confined same-filesystem rename and journaled cross-filesystem relocation.

use std::ffi::OsString;
use std::io;
use std::path::PathBuf;

use nix::errno::Errno;
use nix::fcntl::OFlag;

use super::cache::{BlockCache, BlockPool, BlockStorage};
use super::confined_fs::FileOpenOptions;
use super::relocate_fs::{
    MoveCtx, is_errno, open_parent, prune_empty_dirs, reloc_err, reloc_names, settle_backup,
    split_rel_path, stash_existing,
};
use super::relocate_journal::{
    drop_backups, roll_forward, rollback_renames, settle_journal, sync_dst_parents,
    verify_destinations, with_dst_parent, with_parent, write_journal,
};
use super::{MoveFileEntry, MoveJournal, MovePhase};

pub use super::relocate_fs::{RelocateError, RelocateOutcome, RelocateRequest};
pub use super::relocate_journal::{
    JournalRecovery, encode_journal, parse_journal, read_journal_file, recover_journal,
};

/// Flushes cached blocks, evicts open file descriptors, and relocates torrent files.
pub fn relocate_torrent(
    torrent_id: u64,
    cache: &mut BlockCache,
    pool: &mut BlockPool,
    storage: &mut dyn BlockStorage,
    req: &RelocateRequest<'_>,
) -> Result<RelocateOutcome, RelocateError> {
    cache
        .flush_torrent(pool, torrent_id, storage)
        .map_err(|e| reloc_err(req.source_root_path, req.destination_root_path, e))?;
    storage.close_torrent_files(torrent_id);
    relocate_files(req)
}

pub fn relocate_files(req: &RelocateRequest<'_>) -> Result<RelocateOutcome, RelocateError> {
    let ctx = MoveCtx::from_req(req);
    if ctx.same_dir()? {
        return Ok(RelocateOutcome::SameParent);
    }
    let src_dev = ctx.src_dir.dev().map_err(|e| ctx.root_err(e))?;
    let dst_dev = ctx.dst_dir.dev().map_err(|e| ctx.root_err(e))?;
    if src_dev != dst_dev {
        return relocate_cross_fs(req);
    }

    let mut moved = 0usize;
    let mut renamed = Vec::new();
    for (idx, rel) in req.files.iter().enumerate() {
        let Some((src_parent, dst_parent, leaf, _)) = ctx.prepare_pair(rel)? else {
            continue;
        };
        let backup = match stash_existing(&dst_parent, leaf) {
            Ok(backup) => backup,
            Err(err) => {
                rollback_renames(renamed);
                return Err(ctx.err(rel, err));
            }
        };
        match src_parent.rename_to(leaf, &dst_parent, leaf) {
            Ok(()) => {
                moved += 1;
                renamed.push((src_parent, dst_parent, leaf, backup));
            }
            Err(err) if is_errno(&err, Errno::EXDEV) => {
                settle_backup(&dst_parent, leaf, backup.as_ref(), true);
                let tail = RelocateRequest {
                    files: req.files.get(idx..).unwrap_or_default(),
                    ..*req
                };
                return match relocate_cross_fs(&tail) {
                    Ok(RelocateOutcome::Moved { files_moved, .. }) => {
                        drop_backups(&renamed);
                        Ok(RelocateOutcome::Moved {
                            files_moved: moved + files_moved,
                            cross_fs: true,
                        })
                    }
                    Ok(RelocateOutcome::SameParent) => {
                        drop_backups(&renamed);
                        Ok(RelocateOutcome::Moved {
                            files_moved: moved,
                            cross_fs: false,
                        })
                    }
                    Err(err) => {
                        rollback_renames(renamed);
                        Err(err)
                    }
                };
            }
            Err(err) => {
                settle_backup(&dst_parent, leaf, backup.as_ref(), true);
                rollback_renames(renamed);
                return Err(ctx.err(rel, err));
            }
        }
    }
    drop_backups(&renamed);
    prune_empty_dirs(ctx.src_dir, req.files, ctx.profile);
    Ok(RelocateOutcome::Moved {
        files_moved: moved,
        cross_fs: false,
    })
}

pub fn relocate_cross_fs(req: &RelocateRequest<'_>) -> Result<RelocateOutcome, RelocateError> {
    let ctx = MoveCtx::from_req(req);
    if ctx.same_dir()? {
        return Ok(RelocateOutcome::SameParent);
    }
    let mut entries = Vec::new();
    for rel in req.files {
        if let Some((_, _, _, expected_len)) = ctx.prepare_pair(rel)? {
            entries.push(MoveFileEntry {
                source: rel.clone(),
                destination: rel.clone(),
                expected_len,
            });
        }
    }
    if entries.is_empty() {
        prune_empty_dirs(ctx.src_dir, req.files, ctx.profile);
        return Ok(RelocateOutcome::Moved {
            files_moved: 0,
            cross_fs: true,
        });
    }
    let journal = MoveJournal {
        info_hash: req.info_hash,
        source_root: req.source_root_path.to_path_buf(),
        destination_root: req.destination_root_path.to_path_buf(),
        files: entries,
        phase: MovePhase::Copying,
    };
    run_cross_fs(&ctx, journal, &mut write_journal)
}

type Persist<'a> = dyn FnMut(&MoveCtx<'_>, &MoveJournal) -> Result<(), RelocateError> + 'a;

/// Drives the stage/commit/verify/unlink phases, persisting the journal through `persist`.
fn run_cross_fs(
    ctx: &MoveCtx<'_>,
    mut journal: MoveJournal,
    persist: &mut Persist<'_>,
) -> Result<RelocateOutcome, RelocateError> {
    persist(ctx, &journal)?;
    let mut placement = Placement::default();
    if let Err(err) = place_and_verify(ctx, &mut journal, &mut placement, persist) {
        let (created, clean) = placement.undo(ctx);
        prune_empty_dirs(ctx.dst_dir, &created, ctx.profile);
        if let Err(keep) = settle_journal(ctx, &journal, clean) {
            log::warn!("Relocate rollback incomplete; journal kept: {keep}");
        }
        return Err(err);
    }
    if let Err(err) = roll_forward(ctx, &journal) {
        // Data is already complete and verified at the destination; a failed source unlink
        // leaves a leftover copy (and the journal, for boot recovery) but must not fail the move.
        log::warn!("Relocated files verified; source cleanup failed: {err}");
    }
    for (rel, backup) in &placement.committed {
        with_parent(ctx, rel, |dir, leaf| {
            Ok(settle_backup(dir, leaf, backup.as_ref(), false))
        });
    }
    Ok(RelocateOutcome::Moved {
        files_moved: journal.files.len(),
        cross_fs: true,
    })
}

/// Phase 1 stages and verifies every copy without touching a destination path; phase 2
/// renames the stages into place, then the destinations are verified again.
fn place_and_verify(
    ctx: &MoveCtx<'_>,
    journal: &mut MoveJournal,
    placement: &mut Placement,
    persist: &mut Persist<'_>,
) -> Result<(), RelocateError> {
    for entry in &journal.files {
        placement.stage(ctx, entry)?;
    }
    sync_dst_parents(ctx, &journal.files)?;
    placement.commit(ctx)?;
    sync_dst_parents(ctx, &journal.files)?;
    journal.phase = MovePhase::Verifying;
    persist(ctx, journal)?;
    verify_destinations(ctx, &journal.files)?;
    journal.phase = MovePhase::UnlinkingSource;
    persist(ctx, journal)
}

/// What a cross-filesystem move has put at the destination so far.
#[derive(Default)]
struct Placement {
    /// Destinations with the exact stage leaf this run created and has not committed yet.
    staged: Vec<(PathBuf, OsString)>,
    /// Committed destinations with the backup leaf of the file each replaced, if any.
    committed: Vec<(PathBuf, Option<OsString>)>,
}

impl Placement {
    fn stage(&mut self, ctx: &MoveCtx<'_>, entry: &MoveFileEntry) -> Result<(), RelocateError> {
        let rel = &entry.source;
        let read = FileOpenOptions::new(OFlag::O_RDONLY, 0);
        let (mut src_file, _) =
            (ctx.src_dir.open_file(rel, read, ctx.profile)).map_err(|e| ctx.err(rel, e))?;
        let (parents, leaf) = split_rel_path(&entry.destination).map_err(|e| ctx.err(rel, e))?;
        let dir = open_parent(ctx.dst_dir, &parents, ctx.profile, true)
            .map_err(|e| ctx.err(rel, e))?
            .ok_or_else(|| ctx.errno(rel, Errno::ENOENT))?;
        let write = FileOpenOptions::new(OFlag::O_WRONLY | OFlag::O_CREAT | OFlag::O_EXCL, 0o666);
        let mut created = None;
        for name in reloc_names(leaf, "tmp") {
            match dir.open_file(&name, write, ctx.profile) {
                Ok((file, _)) => {
                    created = Some(file);
                    self.staged.push((entry.destination.clone(), name));
                    break;
                }
                Err(err) if is_errno(&err, Errno::EEXIST) => {}
                Err(err) => return Err(ctx.err(rel, err)),
            }
        }
        let mut dst_file = created.ok_or_else(|| ctx.errno(rel, Errno::EEXIST))?;
        let copied = io::copy(&mut src_file, &mut dst_file).map_err(|e| ctx.err(rel, e.into()))?;
        dst_file.sync_all().map_err(|e| ctx.err(rel, e.into()))?;
        let staged_len = dst_file
            .metadata()
            .map_err(|e| ctx.err(rel, e.into()))?
            .len();
        if copied != entry.expected_len || staged_len != entry.expected_len {
            return Err(ctx.errno(rel, Errno::EIO));
        }
        Ok(())
    }

    /// Renames every stage into place, stashing whatever each one replaces.
    fn commit(&mut self, ctx: &MoveCtx<'_>) -> Result<(), RelocateError> {
        let mut pending = std::mem::take(&mut self.staged).into_iter();
        while let Some((rel, stage)) = pending.next() {
            let res = with_dst_parent(ctx, &rel, |dir, leaf| {
                let backup = stash_existing(dir, leaf)?;
                match dir.rename_to(&stage, dir, leaf) {
                    Ok(()) => Ok(backup),
                    Err(err) => {
                        settle_backup(dir, leaf, backup.as_ref(), true);
                        Err(err)
                    }
                }
            });
            match res {
                Ok(backup) => self.committed.push((rel, backup)),
                Err(err) => {
                    self.staged.push((rel, stage));
                    self.staged.extend(pending);
                    return Err(err);
                }
            }
        }
        Ok(())
    }

    /// Best-effort undo, newest first: restores stashed files and unlinks only this run's
    /// stages and the destinations it created. Returns those created paths and whether all worked.
    fn undo(self, ctx: &MoveCtx<'_>) -> (Vec<PathBuf>, bool) {
        let mut clean = true;
        let mut created = Vec::new();
        for (rel, backup) in self.committed.into_iter().rev() {
            clean &= with_parent(ctx, &rel, |dir, leaf| match &backup {
                Some(_) => Ok(settle_backup(dir, leaf, backup.as_ref(), true)),
                None => dir.unlink(leaf).map(|()| true),
            });
            if backup.is_none() {
                created.push(rel);
            }
        }
        for (rel, stage) in self.staged {
            clean &= with_parent(ctx, &rel, |dir, _| dir.unlink(&stage).map(|()| true));
        }
        (created, clean)
    }
}

#[cfg(test)]
mod tests;
